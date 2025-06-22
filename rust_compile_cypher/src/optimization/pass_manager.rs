use crate::execution_plan::ExecutionPlan;

impl ExecutionPlan{
    pub fn pass_manager(&mut self){
        self.push_down_node_prop_filter();
        self.push_down_vid_filter();
        // self.push_down_edge_filter();
    }
}