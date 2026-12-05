use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use std::collections::HashMap;
use libsql::{Connection, params};
use rayon::prelude::*;
use crate::error::Result;

const CHUNK_SIZE: usize = 4096;

pub struct SyncFileDTO {
    pub virtual_path: String,
    pub host_path: PathBuf,
    pub content: Vec<u8>,
    pub mtime: i64,
}

pub async fn push_to_agentfs(
    db_conn: &Connection,
    host_dir: &Path,
    virtual_root: &str,
) -> Result<()> {
    // 1. Gather all files using ignore::WalkBuilder
    let mut builder = ignore::WalkBuilder::new(host_dir);
    builder.hidden(true)
           .git_ignore(true)
           .ignore(true);
           
    // Explicitly ignore massive dependency directories to prevent hangs
    builder.filter_entry(|entry| {
        let name = entry.file_name().to_string_lossy();
        !name.contains("node_modules") 
        && !name.contains(".git") 
        && !name.contains("target") 
        && !name.contains("dist") 
        && !name.contains(".next") 
        && !name.contains("build")
    });
           
    // We add hardcoded ignores for massive directories
    builder.add_custom_ignore_filename(".agentfs");
    
    let mut paths = Vec::new();
    for result in builder.build() {
        if let Ok(entry) = result {
            if entry.file_type().map_or(false, |ft| ft.is_file()) {
                let name = entry.file_name().to_string_lossy();
                if name == "agentfs.db"
                    || name == "agentfs.db-wal"
                    || name == "agentfs.db-shm"
                    || name == "zipfy-shared-session.db"
                    || name == "zipfy-shared-session.db-wal"
                    || name == "zipfy-shared-session.db-shm"
                {
                    continue;
                }
                paths.push(entry.into_path());
            }
        }
    }

    println!("[Sync] Discovered {} files. Parallel processing...", paths.len());

    // 2. Parallel read and metadata check
    let dtos: Vec<SyncFileDTO> = paths.par_iter().filter_map(|path| {
        let metadata = std::fs::metadata(path).ok()?;
        let mtime = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
        
        let content = std::fs::read(path).ok()?;
        
        // Compute the virtual path
        let rel_path = path.strip_prefix(host_dir).ok()?;
        let virtual_path = format!("{}/{}", virtual_root.trim_end_matches('/'), rel_path.to_string_lossy().replace("\\", "/"));
        
        Some(SyncFileDTO {
            virtual_path,
            host_path: path.clone(),
            content,
            mtime,
        })
    }).collect();

    println!("[Sync] Processed {} files into memory. Initiating SQLite writes...", dtos.len());

    // 3. SQLite VFS Simulation
    db_conn.execute("BEGIN IMMEDIATE", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
    
    // We need to resolve dentries. Let's load the whole dentry tree into memory for fast resolution.
    let mut tree_map: HashMap<(i64, String), i64> = HashMap::new(); // (parent_ino, name) -> ino
    let mut max_ino: i64 = 1;

    let mut rows = db_conn.query("SELECT parent_ino, name, ino FROM fs_dentry", ()).await.map_err(|e| crate::error::StorageError::Database(format!("Select fs_dentry failed: {}", e)))?;
    while let Ok(Some(row)) = rows.next().await {
        let parent_ino: i64 = row.get(0).unwrap();
        let name: String = row.get(1).unwrap();
        let ino: i64 = row.get(2).unwrap();
        tree_map.insert((parent_ino, name), ino);
        if ino > max_ino { max_ino = ino; }
    }

    let current_time = std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;

    for dto in dtos {
        let segments: Vec<&str> = dto.virtual_path.trim_start_matches('/').split('/').collect();
        let mut parent_ino = 1; // Root
        
        // Create directories
        for i in 0..segments.len() - 1 {
            let name = segments[i];
            
            let next_ino = if let Some(&ino) = tree_map.get(&(parent_ino, name.to_string())) {
                ino
            } else {
                max_ino += 1;
                let new_ino = max_ino;
                tree_map.insert((parent_ino, name.to_string()), new_ino);
                
                let mut ins_dir = db_conn.prepare("INSERT INTO fs_inode (ino, mode, atime, mtime, ctime) VALUES (?, 16877, ?, ?, ?)").await.unwrap();
                ins_dir.execute(params![new_ino, current_time, current_time, current_time]).await.unwrap();
                
                let mut ins_dentry = db_conn.prepare("INSERT INTO fs_dentry (name, parent_ino, ino) VALUES (?, ?, ?)").await.unwrap();
                ins_dentry.execute(params![name.to_string(), parent_ino, new_ino]).await.unwrap();
                new_ino
            };
            
            parent_ino = next_ino;
        }

        // File handling
        let file_name = segments.last().unwrap().to_string();
        let file_ino = if let Some(&ino) = tree_map.get(&(parent_ino, file_name.clone())) {
            ino
        } else {
            max_ino += 1;
            let new_ino = max_ino;
            tree_map.insert((parent_ino, file_name.clone()), new_ino);
            
            let mut ins_dentry = db_conn.prepare("INSERT INTO fs_dentry (name, parent_ino, ino) VALUES (?, ?, ?)").await.unwrap();
            ins_dentry.execute(params![file_name.clone(), parent_ino, new_ino]).await.unwrap();
            new_ino
        };

        // Upsert inode
        let mut ins_file = db_conn.prepare("INSERT OR REPLACE INTO fs_inode (ino, mode, size, atime, mtime, ctime) VALUES (?, 33188, ?, ?, ?, ?)").await.unwrap();
        ins_file.execute(params![file_ino, dto.content.len() as i64, current_time, dto.mtime, current_time]).await.unwrap();

        // Clear old chunks
        let mut del_chunks = db_conn.prepare("DELETE FROM fs_data WHERE ino = ?").await.unwrap();
        del_chunks.execute(params![file_ino]).await.unwrap();

        // Insert new chunks
        let chunks = dto.content.chunks(CHUNK_SIZE);
        for (i, chunk) in chunks.enumerate() {
            let mut ins_chunk = db_conn.prepare("INSERT INTO fs_data (ino, chunk_index, data) VALUES (?, ?, ?)").await.unwrap();
            ins_chunk.execute(params![file_ino, i as i64, chunk.to_vec()]).await.unwrap();
        }
    }

    db_conn.execute("COMMIT", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
    
    println!("[Sync] Database commit complete.");
    Ok(())
}

pub async fn pull_from_agentfs(
    db_conn: &Connection,
    host_dir: &Path,
    virtual_root: &str,
) -> Result<()> {
    // We will extract all files from the virtual root and write them to the host_dir
    // Wait, let's implement this simply by extracting the full fs_dentry tree
    
    let mut children_map: HashMap<i64, Vec<(String, i64)>> = HashMap::new(); // parent_ino -> [(name, ino)]
    let mut inodes: HashMap<i64, i64> = HashMap::new(); // ino -> mode
    
    let mut rows = db_conn.query("SELECT ino, mode FROM fs_inode", ()).await.map_err(|e| crate::error::StorageError::Database(format!("Select fs_inode failed: {}", e)))?;
    while let Ok(Some(row)) = rows.next().await {
        let ino: i64 = row.get(0).unwrap();
        let mode: i64 = row.get(1).unwrap();
        inodes.insert(ino, mode);
    }
    
    let mut rows = db_conn.query("SELECT parent_ino, name, ino FROM fs_dentry", ()).await.map_err(|e| crate::error::StorageError::Database(format!("Select fs_dentry failed: {}", e)))?;
    while let Ok(Some(row)) = rows.next().await {
        let parent_ino: i64 = row.get(0).unwrap();
        let name: String = row.get(1).unwrap();
        let ino: i64 = row.get(2).unwrap();
        children_map.entry(parent_ino).or_default().push((name, ino));
    }
    
    // Recursive extraction
    let mut files_to_write: Vec<(PathBuf, i64)> = Vec::new(); // (host_path, ino)
    
    fn traverse(
        current_ino: i64, 
        current_virtual: String, 
        virtual_root: &str, 
        host_dir: &Path, 
        children_map: &HashMap<i64, Vec<(String, i64)>>, 
        inodes: &HashMap<i64, i64>,
        files_to_write: &mut Vec<(PathBuf, i64)>
    ) {
        if let Some(children) = children_map.get(&current_ino) {
            for (name, ino) in children {
                if name.contains("node_modules") 
                    || name.contains(".git") 
                    || name.contains("target") 
                    || name.contains("dist") 
                    || name.contains(".next") 
                    || name.contains("build") {
                    continue;
                }
                let next_virtual = if current_virtual == "/" { format!("/{}", name) } else { format!("{}/{}", current_virtual, name) };
                
                let is_dir = inodes.get(ino).unwrap_or(&0) & 16384 != 0;
                
                if is_dir {
                    traverse(*ino, next_virtual, virtual_root, host_dir, children_map, inodes, files_to_write);
                } else if next_virtual.starts_with(virtual_root) {
                    let rel_path = next_virtual.strip_prefix(virtual_root).unwrap().trim_start_matches('/');
                    let host_path = host_dir.join(rel_path);
                    files_to_write.push((host_path, *ino));
                }
            }
        }
    }
    
    traverse(1, "/".to_string(), virtual_root, host_dir, &children_map, &inodes, &mut files_to_write);
    
    println!("[Pull] Found {} files in AgentFS to pull. Processing...", files_to_write.len());
    
    // For each file, we need to extract fs_data chunks and write them
    for (host_path, ino) in files_to_write {
        if let Some(parent) = host_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        
        let mut content = Vec::new();
        let mut chunks = db_conn.prepare("SELECT data FROM fs_data WHERE ino = ? ORDER BY chunk_index ASC").await.unwrap();
        let mut res = chunks.query(params![ino]).await.unwrap();
        while let Ok(Some(row)) = res.next().await {
            let chunk: Vec<u8> = row.get(0).unwrap();
            content.extend(chunk);
        }
        
        // Blindly overwrite
        if let Err(e) = std::fs::write(&host_path, content) {
            eprintln!("[Pull] Error writing to {}: {}", host_path.display(), e);
        }
    }
    
    println!("[Pull] Sync complete.");
    Ok(())
}
