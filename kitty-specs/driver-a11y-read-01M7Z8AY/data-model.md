# Data model
- `WindowId{generation,handle}`, `NodeId{generation,handle}`; string form `g<gen>:<handle>`.
- `WindowInfo{id,title,app,pid,bounds,focused,state}`.
- `NodeInfo{id,role,name,value,states,actions,bounds,text,children}`; empty fields omitted unless verbose.
- `Limits{depth,nodes,bytes}`; `ListResult{nodes,truncated,clamped}`.
- `Selector{alternatives:[Chain]}`, `Chain{steps:[(Combinator,Compound)],nth}`, `Compound{role,attrs,states}`.
