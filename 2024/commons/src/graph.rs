#![allow(unused, dead_code)]

use std::{
    cell::RefCell,
    rc::{Rc, Weak},
    usize,
};

// The <T> is the user-defined data type stored in every Node.
pub struct Node<T> {
    index: usize,
    data: T,
    // Adjacency list is a list of Weak<T> because we want the graph object itself to own
    // all of the Nodes, and a node should contain non-owning references to all of
    // its neighbours.
    neighbours: Vec<Weak<RefCell<Node<T>>>>,
}

// Assume that the Graph is undirected for the moment, so all edges are symmetric.
pub struct Graph<T> {
    nodes: Vec<Rc<RefCell<Node<T>>>>,
}

impl<T> Graph<T> {
    pub fn new() -> Self {
        Graph { nodes: Vec::new() }
    }

    pub fn nodes(&self) -> &Vec<Rc<RefCell<Node<T>>>> {
        &self.nodes
    }

    pub fn order(&self) -> usize {
        self.nodes.len()
    }

    pub fn add_node(&mut self, data: T) {
        let node_id = self.nodes.len();
        self.nodes.push(Rc::new(RefCell::new(Node {
            index: node_id,
            data,
            neighbours: Vec::new(),
        })));
    }

    pub fn add_edge(&mut self, src: usize, dst: usize) {
        // Add an edge in the graph from "src" to "dst". Since the graph
        // is undirected, need to add each node into each other's list of neighbours.
        let src_node = &self.nodes[src];
        let dst_node = &self.nodes[dst];

        // Mutate both nodes' "neighbours" list with weak pointers to each other.
        src_node
            .borrow_mut()
            .neighbours
            .push(Rc::downgrade(dst_node));
        dst_node
            .borrow_mut()
            .neighbours
            .push(Rc::downgrade(src_node));
    }
}

#[cfg(test)]
mod test {
    use super::Graph;
    use super::Node;

    #[test]
    fn test_graph_nodes() {
        let g: Graph<usize> = Graph::new();
        assert_eq!(g.order(), 0);
    }
}
