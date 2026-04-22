//! Parse `snmptranslate -Tp` output into a nested tree.
//!
//! Lines look like: `+--name(123)` with indentation using `|  ` and spaces.
//! Depth is derived from the column of `+--` (3 characters per level).

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MibNode {
    pub name: String,
    /// Full numeric OID for this node (e.g. `1.3.6.1.4.1`)
    pub oid: String,
    pub children: Vec<MibNode>,
    /// Suggested default for UI: expand shallow nodes only.
    pub expanded: bool,
}

/// Parse one line: returns `(depth, name, oid_component)`.
pub fn parse_line(line: &str) -> Option<(usize, String, u32)> {
    let pos = line.find("+--")?;
    let depth = pos / 3;
    let rest = &line[pos + 3..];
    let paren = rest.find('(')?;
    let close = rest.find(')')?;
    let name = rest[..paren].trim().to_string();
    let num: u32 = rest[paren + 1..close].parse().ok()?;
    Some((depth, name, num))
}

/// Build tree from full `snmptranslate` stdout.
pub fn parse_tree(output: &str) -> Vec<MibNode> {
    let mut roots: Vec<MibNode> = Vec::new();
    let mut stack: Vec<(usize, MibNode)> = Vec::new();

    for line in output.lines() {
        if let Some((depth, name, num)) = parse_line(line) {
            let node = MibNode {
                name: name.clone(),
                oid: num.to_string(),
                children: Vec::new(),
                expanded: depth < 6,
            };

            while let Some((d, _)) = stack.last() {
                if *d >= depth {
                    let (_, n) = stack.pop().unwrap();
                    if let Some((_, parent)) = stack.last_mut() {
                        parent.children.push(n);
                    } else {
                        roots.push(n);
                    }
                } else {
                    break;
                }
            }
            stack.push((depth, node));
        }
    }

    while let Some((_, n)) = stack.pop() {
        if let Some((_, parent)) = stack.last_mut() {
            parent.children.push(n);
        } else {
            roots.push(n);
        }
    }

    build_oids(&mut roots, "");
    roots
}

fn build_oids(nodes: &mut [MibNode], parent_oid: &str) {
    for node in nodes {
        node.oid = if parent_oid.is_empty() {
            node.oid.clone()
        } else {
            format!("{}.{}", parent_oid, node.oid)
        };
        build_oids(&mut node.children, &node.oid);
    }
}

/// Count nodes (for status messages and tests).
pub fn count_nodes(nodes: &[MibNode]) -> usize {
    nodes.iter().map(|n| 1 + count_nodes(&n.children)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_line_iso() {
        let t = parse_line("+--iso(1)").unwrap();
        assert_eq!(t, (0, "iso".into(), 1));
    }

    #[test]
    fn parse_line_indented() {
        let t = parse_line("      +--org(3)").unwrap();
        assert_eq!(t, (2, "org".into(), 3));
    }

    #[test]
    fn simple_tree_oids() {
        let s = "+--iso(1)\n   |\n   +--org(3)\n";
        let roots = parse_tree(s);
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0].oid, "1");
        assert_eq!(roots[0].children[0].oid, "1.3");
    }
}
