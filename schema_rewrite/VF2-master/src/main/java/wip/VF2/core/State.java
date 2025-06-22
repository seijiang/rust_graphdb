package wip.VF2.core;

import java.io.PrintWriter;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Scanner;

import wip.VF2.graph.Edge;
import wip.VF2.graph.Graph;
import wip.VF2.graph.Node;

public class State {

	public int[] loop_node; //target图上点是否有自环
	public int[] core_1; // stores for each target graph node to which query graph node it maps ("-1" indicates no mapping)
	public int[] core_2; // stores for each query graph node to which target graph node it maps ("-1" indicates no mapping)
	
	public int[] in_1; 	// stores for each target graph node the depth in the search tree at which it entered "T_1 in" or the mapping ("-1" indicates that the node is not part of the set)
	public int[] in_2; 	// stores for each query graph node the depth in the search tree at which it entered "T_2 in" or the mapping ("-1" indicates that the node is not part of the set)
	public int[] out_1; // stores for each target graph node the depth in the search tree at which it entered "T_1 out" or the mapping ("-1" indicates that the node is not part of the set)
	public int[] out_2; // stores for each query graph node the depth in the search tree at which it entered "T_2 out" or the mapping ("-1" indicates that the node is not part of the set)
	 
	public HashSet<Integer> T1in;	// nodes that not yet in the partial mapping, that are the destination of branches start from target graph
	public HashSet<Integer> T1out;	// nodes that not yet in the partial mapping, that are the origin of branches end into target graph
	public HashSet<Integer> T2in;	// nodes that not yet in the partial mapping, that are the destination of branches start from query graph
	public HashSet<Integer> T2out;	// nodes that not yet in the partial mapping, that are the origin of branches end into query graph
	
	public HashSet<Integer> unmapped1;	// unmapped nodes in target graph
	public HashSet<Integer> unmapped2;	// unmapped nodes in query graph

	public HashMap<Integer,String> idx2vlabel; //点label索引到label

	public HashMap<Integer,String> idx2elabel; //边label索引到label
	public int depth = 0; // current depth of the search tree

	public int res_cnt=0;
	public boolean matched = false;
	
	public Graph targetGraph;
	public Graph queryGraph;
	
	/**
	 * Initialize a State
	 * @param targetGraph	The big graph
	 * @param queryGraph	The small graph
	 */
	public State(Graph targetGraph, Graph queryGraph) {
		
		this.targetGraph = targetGraph;
		this.queryGraph = queryGraph;
		
		int targetSize = targetGraph.nodes.size();
		int querySize = queryGraph.nodes.size();
		
		T1in = new HashSet<Integer>(targetSize * 2);
		T1out = new HashSet<Integer>(targetSize * 2);
		T2in = new HashSet<Integer>(querySize * 2);
		T2out = new HashSet<Integer>(querySize * 2);
		
		unmapped1 = new HashSet<Integer>(targetSize * 2);
		unmapped2 = new HashSet<Integer>(querySize * 2);
		
		core_1 = new int[targetSize];
		core_2 = new int[querySize];
		
		in_1 = new int[targetSize];
		in_2 = new int[querySize];
		out_1 = new int[targetSize];
		out_2 = new int[querySize];
		loop_node=new int[targetSize];
		// initialize values ("-1" means no mapping / not contained in the set)
		// initially, all sets are empty and no nodes are mapped
		for (int i = 0 ; i < targetSize ; i++) {
			core_1[i] = -1;
			in_1[i] = -1;
			out_1[i] = -1;
			unmapped1.add(i);
			if(targetGraph.getAdjacencyMatrix()[i][i]!=-1){
				loop_node[i]=1;
			}
		}
		for (int i = 0 ; i < querySize ; i++) {
			core_2[i] = -1;
			in_2[i] = -1;
			out_2[i] = -1;
			unmapped2.add(i);
		}
		this.idx2vlabel=new HashMap<Integer, String>();
		this.idx2vlabel.put(0,"Person");
		this.idx2vlabel.put(1,"Movie");
		this.idx2vlabel.put(2,"User");
		this.idx2vlabel.put(3,"Keyword");
		this.idx2vlabel.put(4,"Genre");

		this.idx2elabel=new HashMap<Integer, String>();
		this.idx2elabel.put(0,"Produce");
		this.idx2elabel.put(1,"Rate");
		this.idx2elabel.put(2,"Has Keyword");
		this.idx2elabel.put(3,"Has Genre");
		this.idx2elabel.put(4,"Is Friend");
//		System.out.println("loop node:"+ Arrays.toString(loop_node));
}
		
	public Boolean inM1(int nodeId) {
		return (core_1[nodeId] > -1);
	}
	
	public Boolean inM2(int nodeId) {
		return (core_2[nodeId] > -1);
	}
	
	public Boolean inT1in(int nodeId) {
		return ((core_1[nodeId] == -1) && (in_1[nodeId] > -1));
	}
	
	public Boolean inT2in(int nodeId) {
		return ((core_2[nodeId] == -1) && (in_2[nodeId] > -1));
	}
	
	public Boolean inT1out(int nodeId) {
		return ((core_1[nodeId] == -1) && (out_1[nodeId] > -1));
	}
	
	public Boolean inT2out(int nodeId) {
		return ((core_2[nodeId] == -1) && (out_2[nodeId] > -1));
	}
	
	public Boolean inT1(int nodeId) {
		return (this.inT1in(nodeId) || this.inT1out(nodeId));
	}
	
	public Boolean inT2(int nodeId) {
		return (this.inT2in(nodeId) || this.inT2out(nodeId));
	}
	
	public Boolean inN1Tilde(int nodeId) {
		return ((core_1[nodeId] == -1) && (in_1[nodeId] == -1) && (out_1[nodeId] == -1));
	}
	
	public Boolean inN2Tilde(int nodeId) {
		return ((core_2[nodeId] == -1) && (in_2[nodeId] == -1) && (out_2[nodeId] == -1));
	}
	
	/**
	 * Add a new match (targetIndex, queryIndex) to the state
	 * @param targetIndex	Index of the node in target graph
	 * @param queryIndex	Index of the node in query graph
	 */
	public void extendMatch(int targetIndex, int queryIndex) {
		int is_loop_node= loop_node[targetIndex];
		core_1[targetIndex] = queryIndex;
		core_2[queryIndex] = targetIndex;
		unmapped1.remove(targetIndex);
		unmapped2.remove(queryIndex);
		T1in.remove(targetIndex);
		T1out.remove(targetIndex);
		T2in.remove(queryIndex);
		T2out.remove(queryIndex);
		if(is_loop_node==1){
			T1in.add(targetIndex);
			T1out.add(targetIndex);
		}
		
		depth++;	// move down one level in the search tree
		
		Node targetNode = targetGraph.nodes.get(targetIndex);
		Node queryNode = queryGraph.nodes.get(queryIndex);

		for (Edge e : targetNode.inEdges) {
			if (in_1[e.source.id] == -1){	// if the note is not in T1in or mapping 
				in_1[e.source.id] = depth;	// 记录其进入到T1in 或 mapping的深度
				if (!inM1(e.source.id))		// if not in M1, add into T1in
					T1in.add(e.source.id);
			}
		}

		for (Edge e : targetNode.outEdges) {
			if (out_1[e.target.id] == -1){	// if the note is not in T1out or mapping 
				out_1[e.target.id] = depth; 
				if (!inM1(e.target.id))		// if not in M1, add into T1out
					T1out.add(e.target.id); 
			}
		}

		for (Edge e : queryNode.inEdges) {
			if (in_2[e.source.id] == -1){	// if the note is not in T2in or mapping
				in_2[e.source.id] = depth; 
				if (!inM2(e.source.id))		// if not in M1, add into T2in
					T2in.add(e.source.id); 
			}
		}

		for (Edge e : queryNode.outEdges) {
			if (out_2[e.target.id] == -1){	// if the note is not in T2out or mapping
				out_2[e.target.id] = depth; 
				if (!inM2(e.target.id))		// if not in M1, add into T2out
					T2out.add(e.target.id); 
			}
		}
			
	}
	
	/**
	 * Remove the match of (targetNodeIndex, queryNodeIndex) for backtrack
	 * @param targetNodeIndex
	 * @param queryNodeIndex
	 */
	public void backtrack(int targetNodeIndex, int queryNodeIndex) {
		
		core_1[targetNodeIndex] = -1;
		core_2[queryNodeIndex] = -1;
		unmapped1.add(targetNodeIndex);
		unmapped2.add(queryNodeIndex);
		
		for (int i = 0 ; i < core_1.length ; i++) {
			if (in_1[i] == depth) {
				in_1[i] = -1;
				T1in.remove(i);
			}
			if (out_1[i] == depth) {
				out_1[i] = -1;
				T1out.remove(i);
			}
		}
		for (int i = 0 ; i < core_2.length ; i++) {
			if (in_2[i] == depth) {
				in_2[i] = -1;
				T2in.remove(i);
			}
			if (out_2[i] == depth) {
				out_2[i] = -1;
				T2out.remove(i);
			}
		}

		// put targetNodeIndex and queryNodeIndex back into Tin and Tout sets if necessary
		if (inT1in(targetNodeIndex))
			T1in.add(targetNodeIndex);
		if (inT1out(targetNodeIndex))
			T1out.add(targetNodeIndex);
		if (inT2in(queryNodeIndex))
			T2in.add(queryNodeIndex);
		if (inT2out(queryNodeIndex))
			T2out.add(queryNodeIndex);
		
		depth--;
	}
	/**
	 * Print the current mapping
	 */
	public void printMapping() {
		for (int i = 0 ; i < core_2.length ; i++) {
			System.out.print("(" + core_2[i] + "-" + i +") ");
		}
		System.out.println();
	}

	/**
	 * Print the current mapping
	 */
	public void printPath() {
		for (int i = 0 ; i < core_2.length ; i++) {
			int vlabel_idx=this.targetGraph.nodes.get(core_2[i]).label;
			System.out.print("(" + core_2[i] + "-" + i + '['+this.idx2vlabel.get(vlabel_idx)+']'+")");
			if(i<core_2.length-1){
				int direction=this.queryGraph.getAdjacencyMatrix()[i][i+1]; //方向是否为从i到i+1
				if (direction!=-1){
					//从左到右
					int elabel_idx=this.targetGraph.getAdjacencyMatrix()[core_2[i]][core_2[i+1]];
					System.out.print("-["+this.idx2elabel.get(elabel_idx)+"]-");
				}else{
					//从右到左
					int elabel_idx=this.targetGraph.getAdjacencyMatrix()[core_2[i+1]][core_2[i]];
					System.out.print("-["+this.idx2elabel.get(elabel_idx)+"]-");
				}
			}
		}
		System.out.println();
	}
	
	/**
	 * Write state to file
	 */
	public void writeMapping(PrintWriter writer){
		for (int i = 0 ; i < core_2.length ; i++) {
			writer.write("(" + core_2[i] + "-" + i + ") ");
		}
		writer.write("\n");
	}
}