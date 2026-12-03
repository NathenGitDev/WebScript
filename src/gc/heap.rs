use super::HeapObject;

/// Stable handle into the collector heap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GcRef(pub usize);
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeapStats { pub allocated:usize, pub live:usize, pub reclaimed:usize }

#[derive(Default)]
pub struct Heap { slots:Vec<Option<HeapObject>>, allocations:usize, reclaimed:usize }
impl Heap {
    pub fn new()->Self{Self::default()}
    pub fn allocate(&mut self,object:HeapObject)->GcRef{
        let id=self.slots.len();self.slots.push(Some(object));self.allocations+=1;GcRef(id)
    }
    pub fn get(&self,reference:GcRef)->Option<&HeapObject>{self.slots.get(reference.0)?.as_ref()}
    pub fn get_mut(&mut self,reference:GcRef)->Option<&mut HeapObject>{self.slots.get_mut(reference.0)?.as_mut()}
    /// Mark objects reachable from roots, then sweep every unmarked allocation.
    pub fn collect(&mut self,roots:&[GcRef])->HeapStats{
        let mut marked=vec![false;self.slots.len()];
        let mut worklist=roots.to_vec();
        while let Some(reference)=worklist.pop(){
            let Some(mark)=marked.get_mut(reference.0) else{continue};
            if *mark{continue;} *mark=true;
            if let Some(object)=self.get(reference){worklist.extend(object.references());}
        }
        let mut reclaimed_now=0;
        for (index,slot) in self.slots.iter_mut().enumerate(){
            if slot.is_some()&&!marked[index]{*slot=None;reclaimed_now+=1;}
        }
        self.reclaimed+=reclaimed_now;
        HeapStats{allocated:self.allocations,live:self.slots.iter().filter(|s|s.is_some()).count(),reclaimed:self.reclaimed}
    }
    pub fn stats(&self)->HeapStats{
        HeapStats{allocated:self.allocations,live:self.slots.iter().filter(|s|s.is_some()).count(),reclaimed:self.reclaimed}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn sweeps_unreachable_and_keeps_reachable_graph(){
        let mut heap=Heap::new();
        let child=heap.allocate(HeapObject::String("kept".into()));
        let root=heap.allocate(HeapObject::Array(vec![child]));
        let _garbage=heap.allocate(HeapObject::String("discard".into()));
        let stats=heap.collect(&[root]);
        assert_eq!(stats.live,2);assert_eq!(stats.reclaimed,1);
        assert!(heap.get(child).is_some());
    }
}
