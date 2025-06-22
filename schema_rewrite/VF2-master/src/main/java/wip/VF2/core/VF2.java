package wip.VF2.core;

import java.util.ArrayList;
import wip.VF2.graph.Edge;
import wip.VF2.graph.Graph;
import wip.VF2.graph.Node;

/**
 * Core Class of VF2 Algorithm
 * @author luo123n
 */
public class VF2 {
	
	/**
	 * Find matches given a query graph and a set of target graphs
	 * @param graphSet		Target graph set
	 * @param queryGraph	Query graph
	 * @return				The state set containing the mappings
	 */
	public ArrayList<State> matchGraphSetWithQuery(ArrayList<Graph> graphSet, Graph queryGraph){
		ArrayList<State> stateSet = new ArrayList<State>();
		for (Graph targetGraph : graphSet){
			State resState = matchGraphPair(targetGraph, queryGraph);
			if (resState.matched){
				stateSet.add(resState);
			}
		}
		
		return stateSet;
	}

	
	/**
	 * Figure out if the target graph contains query graph
	 * @param targetGraph	Big Graph
	 * @param queryGraph	Small Graph
	 * @param state			The state to store the result mapping
	 * @return				Match or not
	 */
	public State matchGraphPair(Graph targetGraph, Graph queryGraph) {
		State state = new State(targetGraph, queryGraph);
		
		matchRecursive(state, targetGraph, queryGraph);
		if(state.res_cnt!=0){
			System.out.println("Found " + state.res_cnt + " maps for: " + queryGraph.name);
		}else{
			System.out.println("Cannot find a map for: " + queryGraph.name);
		}
		return state;
	}
	
	/**
	 * Recursively figure out if the target graph contains query graph
	 * @param state			VF2 State
	 * @param targetGraph	Big Graph
	 * @param queryGraph	Small Graph
	 * @return	Match or not
	 */
	private boolean matchRecursive(State state, Graph targetGraph, Graph queryGraph){
		
		if (state.depth == queryGraph.nodes.size()){	// Found a match
			state.matched = true;
			state.res_cnt+=1;
			state.printPath();
			return false;
		} else {	// Extend the state
			ArrayList<Pair<Integer,Integer>> candidatePairs = genCandidatePairs(state, targetGraph, queryGraph);
//			System.out.println("depth:"+state.depth+",candidate:");
//			for (Pair<Integer, Integer> entry:candidatePairs){
//				System.out.println(entry);
//			}
			for (Pair<Integer, Integer> entry : candidatePairs){
				if (checkFeasibility(state, entry.getKey(), entry.getValue())){
					state.extendMatch(entry.getKey(), entry.getValue()); // extend mapping
//					System.out.println(targetGraph.nodes.size());
					if (matchRecursive(state, targetGraph, queryGraph)){	// Found a match
						return true;
					}
					state.backtrack(entry.getKey(), entry.getValue()); // remove the match added before
				}
			}
		}
		return false;
	}
		
	/**
	 * Generate all candidate pairs given current state
	 * @param state			VF2 State
	 * @param targetGraph	Big Graph
	 * @param queryGraph	Small Graph
	 * @return				Candidate Pairs
	 */
	private ArrayList<Pair<Integer,Integer>> genCandidatePairs(State state, Graph targetGraph, Graph queryGraph) {
		ArrayList<Pair<Integer,Integer>> pairList = new ArrayList<Pair<Integer,Integer>>();
		
		if (!state.T1out.isEmpty() && !state.T2out.isEmpty()){
			// Generate candidates from T1out and T2out if they are not empty
			
			// Faster Version
			// Since every node should be matched in query graph
			// Therefore we can only extend one node of query graph (with biggest id)
			// instead of generate the whole Cartesian product of the target and query
			int queryNodeIndex = -1;
			for (int i : state.T2out) {
				queryNodeIndex = Math.max(i, queryNodeIndex);
			}
			for (int i : state.T1out) {
				pairList.add(new Pair<Integer,Integer>(i, queryNodeIndex));
			}

//			// Slow Version
//			for (int i : state.T1out){
//				for (int j : state.T2out){
//					pairList.add(new Pair<Integer,Integer>(i, j));
//				}
//			}
			return pairList;
		} else if (!state.T1in.isEmpty() && !state.T2in.isEmpty()){
			// Generate candidates from T1in and T2in if they are not empty
			
			// Faster Version
			// Since every node should be matched in query graph
			// Therefore we can only extend one node of query graph (with biggest id)
			// instead of generate the whole Cartesian product of the target and query
			int queryNodeIndex = -1;
			for (int i : state.T2in) {
				queryNodeIndex = Math.max(i, queryNodeIndex);
			}
			for (int i : state.T1in) {
				pairList.add(new Pair<Integer,Integer>(i, queryNodeIndex));
			}
//
//			// Slow Version
//			for (int i : state.T1in){
//				for (int j : state.T2in){
//					pairList.add(new Pair<Integer,Integer>(i, j));
//				}
//			}

			return pairList;
		} else {
			// Generate from all unmapped nodes
			
			// Faster Version
			// Since every node should be matched in query graph
			// Therefore we can only extend one node of query graph (with biggest id)
			// instead of generate the whole Cartesian product of the target and query
			int queryNodeIndex = -1;
			for (int i : state.unmapped2) {
				queryNodeIndex = Math.max(i, queryNodeIndex);
			}
			for (int i : state.unmapped1) {
				pairList.add(new Pair<Integer,Integer>(i, queryNodeIndex));
			}
			
//			 Slow Version
//			for (int i : state.unmapped1){
//				for (int j : state.unmapped2){
//					pairList.add(new Pair<Integer,Integer>(i, j));
//				}
//			}

			return pairList;
		}
	}
		
	/**
	 * Check the feasibility of adding this match
	 * @param state				VF2 State
	 * @param targetNodeIndex	Target Graph Node Index
	 * @param queryNodeIndex	Query Graph Node Index
	 * @return					Feasible or not
	 */
	private Boolean checkFeasibility(State state , int targetNodeIndex , int queryNodeIndex) {
		// Node Label Rule
		// The two nodes must have the same label
		System.out.println("check target:"+targetNodeIndex+",query:"+queryNodeIndex);

//		忽略label检查，最后输出时输出点对应的label
		if (state.queryGraph.nodes.get(queryNodeIndex).label!=-2 && state.targetGraph.nodes.get(targetNodeIndex).label !=
				state.queryGraph.nodes.get(queryNodeIndex).label){
			return false;
		}

		System.out.println("check1 target:"+targetNodeIndex+",query:"+queryNodeIndex);
		// Predecessor Rule and Successor Rule
		if (!checkPredAndSucc(state, targetNodeIndex, queryNodeIndex)){
			return false;
		}
		System.out.println("check2 target:"+targetNodeIndex+",query:"+queryNodeIndex);
		// In Rule and Out Rule
		if (!checkInAndOut(state, targetNodeIndex, queryNodeIndex)){
			return false;
		}
		System.out.println("check3 target:"+targetNodeIndex+",query:"+queryNodeIndex);
		// New Rule
		if (!checkNew(state, targetNodeIndex, queryNodeIndex)){
			return false;
		}
		System.out.println("target:"+targetNodeIndex+",query:"+queryNodeIndex+",is feasible");
		return true; 
	}
	
	/**
	 * Check the predecessor rule and successor rule
	 * It ensures the consistency of the partial matching
	 * @param state				VF2 State
	 * @param targetNodeIndex	Target Graph Node Index
	 * @param queryNodeIndex	Query Graph Node Index
	 * @return					Feasible or not
	 */
	private Boolean checkPredAndSucc(State state, int targetNodeIndex , int queryNodeIndex) {
		
		Node targetNode = state.targetGraph.nodes.get(targetNodeIndex);
		Node queryNode = state.queryGraph.nodes.get(queryNodeIndex);
		int[][] targetAdjacency = state.targetGraph.getAdjacencyMatrix();
		int[][] queryAdjacency = state.queryGraph.getAdjacencyMatrix();
		
		// Predecessor Rule
		// For all mapped predecessors of the query node, 
		// there must exist corresponding predecessors of target node.
		// Vice Versa

		//对于target Node中已经匹配的源点，必须在query graph中存在对应的边
		for (Edge e : targetNode.inEdges) {
			if (state.loop_node[e.source.id]==1){
				continue;
			}
			if (state.core_1[e.source.id] > -1) {
				if (queryAdjacency[state.core_1[e.source.id]][queryNodeIndex] == -1){
					return false;	// not such edge in target graph
				} else if (queryAdjacency[state.core_1[e.source.id]][queryNodeIndex]!=-2 && queryAdjacency[state.core_1[e.source.id]][queryNodeIndex] != e.label) {
					return false;	// label doesn't match
				}
			}
		}

		//对于query Node中已经匹配的源点，必须在target graph中存在对应的边
		for (Edge e : queryNode.inEdges) {
			if (state.core_2[e.source.id] > -1) {
				if (targetAdjacency[state.core_2[e.source.id]][targetNodeIndex] == -1){
					return false;	// not such edge in target graph
				} else if (e.label!=-2 &&  targetAdjacency[state.core_2[e.source.id]][targetNodeIndex] != e.label){
					return false;	// label doesn't match
				}
			}
		}
		
		// Successsor Rule
		// For all mapped successors of the query node,
		// there must exist corresponding successors of the target node
		// Vice Versa

		//对于target Node中已经匹配的终点，必须在query graph中存在对应的边
		for (Edge e : targetNode.outEdges) {
			if (state.loop_node[e.target.id]==1){
				continue;
			}
			if (state.core_1[e.target.id] > -1) {
				if (queryAdjacency[queryNodeIndex][state.core_1[e.target.id]] == -1){
					return false;	// not such edge in target graph
				} else if (queryAdjacency[queryNodeIndex][state.core_1[e.target.id]]!=-2 && queryAdjacency[queryNodeIndex][state.core_1[e.target.id]] != e.label) {
					return false;	// label doesn't match
				}
			}
		}

		//对于query Node中已经匹配的终点，必须在target graph中存在对应的边
		for (Edge e : queryNode.outEdges) {
			if (state.core_2[e.target.id] > -1) {
				if (targetAdjacency[targetNodeIndex][state.core_2[e.target.id]] == -1){
					return false;	// not such edge in target graph
				} else if (e.label!=-2 && targetAdjacency[targetNodeIndex][state.core_2[e.target.id]] != e.label) {
					return false;	// label doesn't match
				}
			}
		}
		
		return true;
	}
	
	/**
	 * Check the in rule and out rule
	 * This prunes the search tree using 1-look-ahead
	 * @param state				VF2 State
	 * @param targetNodeIndex	Target Graph Node Index
	 * @param queryNodeIndex	Query Graph Node Index
	 * @return					Feasible or not
	 */
	private boolean checkInAndOut(State state, int targetNodeIndex , int queryNodeIndex) {
		
		Node targetNode = state.targetGraph.nodes.get(targetNodeIndex);
		Node queryNode = state.queryGraph.nodes.get(queryNodeIndex);
		
		int targetPredCnt = 0, targetSucCnt = 0;
		int queryPredCnt = 0, querySucCnt = 0;
		
		// In Rule
		// The number predecessors/successors of the target node that are in T1in 
		// must be larger than or equal to those of the query node that are in T2in
		for (Edge e : targetNode.inEdges){
			if (state.inT1in(e.source.id)){
				targetPredCnt++;
			}
		}
		for (Edge e : targetNode.outEdges){
			if (state.inT1in(e.target.id)){
				targetSucCnt++;
			}
		}
		for (Edge e : queryNode.inEdges){
			if (state.inT2in(e.source.id)){
				queryPredCnt++;
			}
		}
		for (Edge e : queryNode.outEdges){
			if (state.inT2in(e.target.id)){
				queryPredCnt++;
			}
		}

		System.out.println("in rule:");
		System.out.println("target pred:"+targetPredCnt+" target succ:"+targetSucCnt);
		System.out.println("query pred:"+queryPredCnt+" query succ:"+querySucCnt);
		if (targetPredCnt < queryPredCnt || targetSucCnt < querySucCnt){
			return false;
		}
		// Out Rule
		// The number predecessors/successors of the target node that are in T1out 
		// must be larger than or equal to those of the query node that are in T2out
		targetPredCnt = 0;
		targetSucCnt = 0;
		queryPredCnt = 0;
		querySucCnt = 0;

		for (Edge e : targetNode.inEdges){
			if (state.inT1out(e.source.id)){
				targetPredCnt++;
			}
		}
		for (Edge e : targetNode.outEdges){
			if (state.inT1out(e.target.id)){
				targetSucCnt++;
			}
		}
		for (Edge e : queryNode.inEdges){
			if (state.inT2out(e.source.id)){
				queryPredCnt++;
			}
		}
		for (Edge e : queryNode.outEdges){
			if (state.inT2out(e.target.id)){
				queryPredCnt++;
			}
		}

		System.out.println("out rule:");
		System.out.println("target pred:"+targetPredCnt+" target succ:"+targetSucCnt);
		System.out.println("query pred:"+queryPredCnt+" query succ:"+querySucCnt);
		if (targetPredCnt < queryPredCnt || targetSucCnt < querySucCnt){
			return false;
		}
		return true;
	}

	/**
	 * Check the new rule
	 * This prunes the search tree using 2-look-ahead
	 * @param state				VF2 State
	 * @param targetNodeIndex	Target Graph Node Index
	 * @param queryNodeIndex	Query Graph Node Index
	 * @return					Feasible or not
	 */
	private boolean checkNew(State state, int targetNodeIndex , int queryNodeIndex){

		if(state.loop_node[targetNodeIndex]==1){
			return true;
		}

		Node targetNode = state.targetGraph.nodes.get(targetNodeIndex);
		Node queryNode = state.queryGraph.nodes.get(queryNodeIndex);
		
		int targetPredCnt = 0, targetSucCnt = 0;
		int queryPredCnt = 0, querySucCnt = 0;
		
		// In Rule
		// The number predecessors/successors of the target node that are in N1Tilde
		// must be larger than or equal to those of the query node that are in N2Tilde
		for (Edge e : targetNode.inEdges){
			if (state.inN1Tilde(e.source.id)){
				targetPredCnt++;
			}
		}
		for (Edge e : targetNode.outEdges){
			if (state.inN1Tilde(e.target.id)){
				targetSucCnt++;
			}
		}
		for (Edge e : queryNode.inEdges){
			if (state.inN2Tilde(e.source.id)){
				queryPredCnt++;
			}
		}
		for (Edge e : queryNode.outEdges){
			if (state.inN2Tilde(e.target.id)){
				querySucCnt++;
			}
		}
		System.out.println("new rule:");
		System.out.println("target pred:"+targetPredCnt+" target succ:"+targetSucCnt);
		System.out.println("query pred:"+queryPredCnt+" query succ:"+querySucCnt);
		if (targetPredCnt < queryPredCnt || targetSucCnt < querySucCnt){
			return false;
		}
		
		return true;
	}
}
