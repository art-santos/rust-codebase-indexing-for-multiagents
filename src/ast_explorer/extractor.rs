// edited for cache test
use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_ast::ast::{Statement, Declaration};
use oxc_span::{SourceType, GetSpan};
use std::path::Path;
use std::borrow::Cow;

// =========================================================================
// 1. PURE FUNCTION: LEXICAL QUOTE STRIPPING
// =========================================================================
// * Highlight: This is a strictly pure function enforcing functional programming paradigms.
//   It takes an immutable borrowed string slice (`&str`) and returns a derived slice without side-effects.
// * Professor's Note: By taking and returning `&str` rather than `String`, we leverage Rust's zero-cost 
//   abstractions. The returned slice points to the exact same memory address as the input source, 
//   simply shifting the pointer boundary by 1 byte. No heap allocations occur.
// ! Alert: We must explicitly verify `raw.len() >= 2` via a match guard to prevent a slicing panic 
//   on empty or single-character strings (e.g., `&raw[1..0]` would crash the thread).
// ? Why declarative matching?: Using `chars().next()` and `last()` handles valid UTF-8 characters 
//   safely, whereas byte-level indexing (`raw[0]`) could panic on multibyte emojis or symbols.
//   Learn more about string slicing safety: https://doc.rust-lang.org/book/ch08-02-strings.html#slicing-strings
//
// Example:
//   Input:  "\"@zipfy/db\""
//   Output: "@zipfy/db"
//
// Execution:
//   1. Evaluates the first and last UTF-8 characters of the slice.
//   2. If both are identical quotes (single or double) and the string has valid length, 
//      it mathematically slices the bounds: `&raw[1..raw.len() - 1]`.
//   3. Fallback: If no quotes exist, it passes the original slice through untouched.
#[inline(always)]
fn strip_quotes(raw: &str) -> &str {
    match (raw.chars().next(), raw.chars().last()) {
        (Some('"'), Some('"')) | (Some('\''), Some('\'')) if raw.len() >= 2 => {
            &raw[1..raw.len() - 1]
        }
        _ => raw,
    }
}

/// Parses a TypeScript or JavaScript file and extracts strictly architectural signatures.
///
/// This function utilizes `oxc` to generate a high-speed AST. It walks the tree, entirely
/// ignores logic implementation (function bodies, variable assignments, loops, HTML),
/// and extracts only exported interfaces, types, functions, and variables.
///
/// # Examples
/// 
/// ```
/// use std::path::Path;
/// use opencode_search::ast_explorer::extractor::extract_signatures_and_imports;
/// 
/// let source = "export function test(a: string) { return a; }";
/// let analysis = extract_signatures_and_imports(Path::new("test.ts"), source);
/// assert_eq!(analysis.signatures, "export function test(a: string);");
/// ```
/// 
/// # Panics
/// 
/// This function relies on `oxc_span` for string slicing. It may panic if the AST
/// returns misaligned byte boundaries, though this is virtually impossible under standard
/// `oxc_parser` behavior unless the underlying file encoding is severely corrupted.
/// The structured results of our zero-cost, high-speed AST file parser.
#[derive(Debug, Clone)]
pub struct FileAnalysis<'a> {
    /// Exported type signatures and API surface of the file.
    pub signatures: Cow<'a, str>,
    /// Resolved absolute/relative import references.
    pub imports: Vec<Cow<'a, str>>,
    /// List of all top-level functions, classes, and types inside the file.
    pub internal_blocks: Vec<String>,
    /// Classification roles computed heuristically from imports.
    pub architectural_roles: Vec<&'static str>,
}

// =========================================================================
// 2. ZERO-COST ABSTRACT SIGNATURE EXTRACTION: COW Lifetimes
// =========================================================================
pub fn extract_signatures_and_imports<'a>(_file_path: &Path, source: &'a str) -> FileAnalysis<'a> {
    // =========================================================================
    // 3. AST INITIALIZATION & MEMORY ARENAS
    // =========================================================================
    
    // * Professor's Context: The `Allocator` is a memory arena. Instead of allocating every 
    //   single AST node on the heap individually (which is slow and fragments memory), 
    //   `oxc` uses an arena. All nodes are allocated in a contiguous block of memory and 
    //   are dropped instantly when the `allocator` goes out of scope.
    //   Learn more about Arena Allocation: https://rust-unofficial.github.io/patterns/anti_patterns/arena.html
    let allocator = Allocator::default();
    
    // * Professor's Context: `SourceType` configures the parser. By explicitly enabling 
    //   TypeScript and Modules, we instruct the lexer to expect `export`, `import`, and type annotations.
    let source_type = SourceType::default().with_typescript(true).with_module(true);
    
    // * Professor's Context: The `Parser` consumes the source string and builds the AST 
    //   inside the `allocator` arena. The `ret` variable holds the parsed program and any syntax errors.
    let ret = Parser::new(&allocator, source, source_type).parse();
    
    // * Professor's Context: `signatures` is a dynamically growable, UTF-8 encoded string.
    //   It will accumulate our formatted export statements. We use a single `String` here 
    //   because we must concatenate arbitrary text (like "export " prefixes) which requires heap allocation.
    //   Learn more: https://doc.rust-lang.org/std/string/struct.String.html
    let mut signatures = String::new();
    
    // * Professor's Context: `imports` is a dynamically growable array (Vector). 
    //   Crucially, it holds `Cow<'a, str>`. `Cow` stands for "Clone-on-Write". 
    //   Because we are slicing directly from the `source` input, we can just store references 
    //   (`Cow::Borrowed`) rather than allocating new strings, saving massive amounts of memory.
    //   Learn more about Cow: https://doc.rust-lang.org/std/borrow/enum.Cow.html
    let mut imports = Vec::new();
    let mut internal_blocks = Vec::new();
    let mut architectural_roles = Vec::new();

    // =========================================================================
    // 4. AST STATEMENT TRAVERSAL & LIFETIME BINDING
    // =========================================================================
    // * Professor's Note: This loop iterates over the top-level body of the Abstract Syntax Tree (AST).
    //   We are matching against `Statement` variants to capture exact lexical imports and exports.
    for stmt in ret.program.body {
        match stmt {
            // * Highlight: Handling direct imports (e.g., `import { X } from "Y"`)
            // Example: `import { User } from '@/models'`
            // Execution: We extract the raw span boundary of the import target, slice the original 
            // string (preventing allocation), pass it through our pure `strip_quotes` function, 
            // and wrap it in a `Cow::Borrowed` to tie it to the original file's lifetime.
            Statement::ImportDeclaration(import) => {
                let span = import.source.span();
                let raw = &source[span.start as usize..span.end as usize];
                let cleaned = strip_quotes(raw);
                imports.push(Cow::Borrowed(cleaned));

                if cleaned.contains("@noddde/core") && !architectural_roles.contains(&"Noddde Architecture") {
                    architectural_roles.push("Noddde Architecture");
                }
                if cleaned.contains("drizzle-orm") && !architectural_roles.contains(&"Database Schema") {
                    architectural_roles.push("Database Schema");
                }
                if cleaned.contains("@effect/platform") && !architectural_roles.contains(&"API Endpoint/Router") {
                    architectural_roles.push("API Endpoint/Router");
                }
            }

            // * Highlight: Handling bulk exports (e.g., `export * from "Y"`)
            // ? Why is this necessary?: In barrel files (index.ts), `export *` acts as an implicit import.
            // We must trace these to accurately build the dependency graph of the codebase.
            // Execution: Identical zero-cost span slicing and pure function transformation as above.
            Statement::ExportAllDeclaration(export_all) => {
                let span = export_all.source.span();
                let raw = &source[span.start as usize..span.end as usize];
                imports.push(Cow::Borrowed(strip_quotes(raw)));
            }

            // * Highlight: Handling named re-exports (e.g., `export { X } from "Y"`)
            // ! Alert: The `decl.source` is an `Option`. We must safely unwrap it using `if let` 
            //   because not all named exports are re-exports from external files (some are local).
            Statement::ExportNamedDeclaration(decl) => {
                if let Some(src) = &decl.source {
                    let span = src.span();
                    let raw = &source[span.start as usize..span.end as usize];
                    imports.push(Cow::Borrowed(strip_quotes(raw)));
                }
                if let Some(decl_inner) = &decl.declaration {
                    match decl_inner {
                        // * Highlight: Parsing standard functions (e.g., `export function foo(a: string): void { ... }`)
                        //   We dynamically calculate the `end` boundary. If the function has an explicit return type, 
                        //   we slice up to the end of the return type. If it lacks a return type, we slice up to the 
                        //   end of the parameter list. This cleanly omits the function `{ body }`.
                        //   Learn more: https://doc.rust-lang.org/std/option/enum.Option.html#method.map_or
                        Declaration::FunctionDeclaration(f) => {
                            if let Some(id) = &f.id {
                                internal_blocks.push(format!("fn {}", id.name.as_str()));
                            }
                            let end = f.return_type.as_ref().map_or(f.params.span().end, |rt| rt.span().end);
                            let sig = format!("export {};", &source[f.span().start as usize..end as usize]);
                            signatures.push_str(&sig);
                            signatures.push_str("\n\n");
                        }

                        // * Highlight: Parsing variable assignments (e.g., `export const X = 3;`)
                        // ! Alert: We must safely locate the `=` assignment operator to strip the value. 
                        //   We traverse backwards from the initializer's start position until we find the `=`.
                        //   This guarantees we only extract `export const X:` without the actual data payload.
                        //   Learn more about string slicing: https://doc.rust-lang.org/std/primitive.str.html#method.trim_end
                        Declaration::VariableDeclaration(v) => {
                            let first_decl = v.declarations.first();
                            for d in &v.declarations {
                                if let oxc_ast::ast::BindingPattern::BindingIdentifier(ident) = &d.id {
                                    internal_blocks.push(format!("var/const {}", ident.name.as_str()));
                                }
                            }
                            let end = first_decl.map_or(v.span().end as usize, |d| {
                                if let Some(init) = &d.init {
                                    let mut eq_pos = init.span().start as usize;
                                    // Search backwards for the assignment operator
                                    while eq_pos > 0 && &source[eq_pos - 1..eq_pos] != "=" {
                                        eq_pos -= 1;
                                    }
                                    if eq_pos > 0 { eq_pos - 1 } else { init.span().start as usize }
                                } else {
                                    d.span().end as usize
                                }
                            });
                            
                            // ? Question: Why map the kind manually? `oxc` represents declaration kinds as an Enum.
                            //   We map them to their literal string equivalents for the final type signature output.
                            let kind = match v.kind {
                                oxc_ast::ast::VariableDeclarationKind::Const => "const",
                                oxc_ast::ast::VariableDeclarationKind::Let => "let",
                                oxc_ast::ast::VariableDeclarationKind::Var => "var",
                                _ => "const"
                            };
                            let start = first_decl.map_or(v.span().start, |d| d.id.span().start);
                            let sig = format!("export {} {};", kind, source[start as usize..end].trim_end());
                            signatures.push_str(&sig);
                            signatures.push_str("\n\n");
                        }

                        // * Highlight: Interface Declarations
                        //   Interfaces do not have implementations/bodies in TypeScript, so we safely slice 
                        //   the exact start and end spans directly from the source code.
                        Declaration::TSInterfaceDeclaration(i) => {
                            internal_blocks.push(format!("interface {}", i.id.name.as_str()));
                            let sig = &source[decl.span().start as usize..decl.span().end as usize];
                            signatures.push_str(sig);
                            signatures.push_str("\n\n");
                        }

                        // * Highlight: TypeScript Type Alias Declarations
                        //   Type aliases are pure declarations, so we slice them entirely directly.
                        Declaration::TSTypeAliasDeclaration(t) => {
                            internal_blocks.push(format!("type {}", t.id.name.as_str()));
                            let sig = &source[decl.span().start as usize..decl.span().end as usize];
                            signatures.push_str(sig);
                            signatures.push_str("\n\n");
                        }

                        // * Highlight: Class Declarations
                        //   Classes have logic implementation bodies. We replace class body contents 
                        //   with a brief stub comment to keep prompt sizes dense and type-oriented.
                        Declaration::ClassDeclaration(c) => {
                            if let Some(id) = &c.id {
                                internal_blocks.push(format!("class {}", id.name.as_str()));
                            }
                            signatures.push_str(&format!("export class {} {{ /* ... */ }}\n\n", c.id.as_ref().map_or("Anonymous", |id| id.name.as_str())));
                        }
                        _ => {}
                    }
                }
            }
            Statement::TSInterfaceDeclaration(i) => {
                internal_blocks.push(format!("interface {}", i.id.name.as_str()));
                let sig = &source[i.span().start as usize..i.span().end as usize];
                signatures.push_str(sig);
                signatures.push_str("\n\n");
            }
            Statement::TSTypeAliasDeclaration(t) => {
                internal_blocks.push(format!("type {}", t.id.name.as_str()));
                let sig = &source[t.span().start as usize..t.span().end as usize];
                signatures.push_str(sig);
                signatures.push_str("\n\n");
            }
            Statement::FunctionDeclaration(f) => {
                if let Some(id) = &f.id {
                    internal_blocks.push(format!("fn {}", id.name.as_str()));
                }
            }
            Statement::ClassDeclaration(c) => {
                if let Some(id) = &c.id {
                    internal_blocks.push(format!("class {}", id.name.as_str()));
                }
            }
            Statement::VariableDeclaration(v) => {
                for d in &v.declarations {
                    if let oxc_ast::ast::BindingPattern::BindingIdentifier(ident) = &d.id {
                        internal_blocks.push(format!("var/const {}", ident.name.as_str()));
                    }
                }
            }
            _ => {}
        }
    }

    FileAnalysis {
        signatures: Cow::Owned(signatures.trim().to_string()),
        imports,
        internal_blocks,
        architectural_roles,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_interface() {
        let source = "export interface User { id: string; name: string; }";
        let analysis = extract_signatures_and_imports(Path::new("test.ts"), source);
        assert!(analysis.signatures.contains("export interface User { id: string; name: string; }"));
        assert!(analysis.imports.is_empty());
    }

    #[test]
    fn test_extract_function() {
        let source = "export function calculateTotal(amount: number): number { return amount * 2; }";
        let analysis = extract_signatures_and_imports(Path::new("test.ts"), source);
        // Should strip the body
        assert_eq!(analysis.signatures, "export function calculateTotal(amount: number): number;");
    }

    #[test]
    fn test_extract_variable() {
        let source = "export const MAX_RETRIES: number = 3;";
        let analysis = extract_signatures_and_imports(Path::new("test.ts"), source);
        // Should strip the initializer
        assert_eq!(analysis.signatures, "export const MAX_RETRIES: number;");
    }

    #[test]
    fn test_extract_imports() {
        let source = "import { db } from '@zipfy/db';\nexport * from './utils';";
        let analysis = extract_signatures_and_imports(Path::new("test.ts"), source);
        assert_eq!(analysis.imports.len(), 2);
        assert_eq!(analysis.imports[0], "@zipfy/db");
        assert_eq!(analysis.imports[1], "./utils");
    }
}
