//created by hhr 2023.02.09

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ResultSetStatistics {
    pub labels_added:i32,   /* Number of labels added as part of a create query. */
    pub vertices_created:i32, /* Number of nodes created as part of a create query. */
    pub properties_set:i32,   /* Number of properties created as part of a create query. */
    pub edges_created:i32,    /* Number of edges created as part of a create query. */
    pub vertices_deleted:i32, /* Number of nodes removed as part of a delete query.*/
    pub edges_deleted:i32, /* Number of edges removed as part of a delete query.*/
}

impl ResultSetStatistics{
    pub fn modified(&self)->bool {
        return self.labels_added > 0 || self.vertices_created > 0 || self.properties_set > 0 ||
               self.edges_created > 0 || self.vertices_deleted > 0 || self.edges_deleted > 0;
    }
}