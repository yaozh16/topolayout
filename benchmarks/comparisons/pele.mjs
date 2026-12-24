// Render measured graphs using the same SVG primitives for both layout engines.
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import { render } from "../../scripts/gallery/render.mjs";
import { loadPele } from "../engines/pele.mjs";
const [, , pele, cli, out] = process.argv;
const reference = await loadPele(pele);
// Preserve historical IDs in the CSVs while reading the public example files.
const cases = {
  T01_empty: "22-empty", T02_single: "21-single", T03_chain: "04-chain", T04_diamond: "03-diamond",
  T05_fan_out: "05-fan-out", T06_fan_in: "06-fan-in", T07_tree: "02-tree", T08_dag: "07-dag",
  T09_long: "08-long-edges", T10_cycle: "09-cycle", T11_loops: "10-self-loops",
  T12_parallel: "11-parallel", T13_bidirectional: "12-bidirectional", T14_disconnected: "13-disconnected",
  T15_mixed: "14-mixed-sizes", T16_dense: "15-crossings", T17_hardware: "16-hardware", T18_channels: "20-channels",
};
const comparisons = {};
const previous = JSON.parse(readFileSync(new URL("../baselines/geometry-7e0a6ea.json", import.meta.url)));
const rectangle = ({x, y, width, height}) => [x, y, width, height];

// Convert either engine’s drawing to the numeric indices used by the metrics.
function numeric(name, input, layout) {
  const labels = layout.nodes.map(n => n.id);
  const ids = new Map(labels.map((label, i) => [label, i]));
  const groups = layout.groups.map(g => ({
    id: g.id, bounds: rectangle(g),
    members: input.nodes.flatMap((node, i) => node.parent === g.id ? [i] : []),
  }));
  const graph = {
    name, width: layout.width, height: layout.height, groups,
    nodes: layout.nodes.map(rectangle), jumps: layout.jumps ?? [],
    edges: layout.edges.map(e => [ids.get(e.source), ids.get(e.target), ...e.points.flat()]),
  };
  return graph;
}

// Keep device and group colors consistent across engines and renderers.
function groupColors(groups,labels) {
  const palette=[["#eef8f6","#1c7a70"],["#eef4fe","#4267ad"]];
  const colors=Object.fromEntries(labels.map(id=>[id,{fill:"#f4f2fc",stroke:"#8265b5"}]));
  groups.forEach(({id,members},i)=>{
    const [fill,stroke]=palette[i%palette.length];
    colors[id]={fill,stroke};
    for(const j of members)colors[labels[j]]={fill:"#fff",stroke};
  });
  return colors;
}

function metrics(g){
  // Ignore sub-micro-unit f64 roundoff for both engines.
  const snap=row=>row.map(v=>Math.round(v*1e6)/1e6);
  g={...g,nodes:g.nodes.map(snap),edges:g.edges.map(snap)};
  let crossings=0,overlap=0,hits=0,collisions=0,bends=0,length=0;
  const segments=[];
  const inside=(x,l,r)=>l<x&&x<r;
  const common=(a,b,c,d)=>Math.max(0,Math.min(b,d)-Math.max(a,c));
  g.nodes.forEach(([x,y,w,h],i)=>{
    for (const [a,b,c,d] of g.nodes.slice(0,i))
      if(common(x,x+w,a,a+c)&&common(y,y+h,b,b+d))collisions++;
  });
  g.edges.forEach(([a,b,...p],id)=>{
    let prev;
    for(let i=2;i<p.length;i+=2){
      const [x,y,u,v]=p.slice(i-2,i+2);
      if(x===u&&y===v) continue;
      const h=y===v;
      if(!h&&x!==u) throw Error(JSON.stringify({x,y,u,v,id,p}));
      const fixed=h?y:x,lo=Math.min(h?x:y,h?u:v),hi=Math.max(h?x:y,h?u:v);
      if(prev!==undefined&&prev!==h)bends++;
      prev=h; length+=hi-lo;
      for(const s of segments){
        if(s.id===id)continue;
        if(h===s.h){if(fixed===s.fixed)overlap+=common(lo,hi,s.lo,s.hi)}
        else if(inside(fixed,s.lo,s.hi)&&inside(s.fixed,lo,hi)) crossings++;
      }
      segments.push({h,fixed,lo,hi,id});
      g.nodes.forEach(([l,t,w,z],i)=>{
        if(i===a||i===b)return;
        if(h?inside(fixed,t,t+z)&&common(lo,hi,l,l+w):inside(fixed,l,l+w)&&common(lo,hi,t,t+z))hits++;
      });
    }
  });
  return [collisions,hits,crossings,overlap,bends,length,g.width*g.height].map(x=>+x.toFixed(2));
}
const csv=["case,engine,node_overlaps,through_nodes,crossings,overlap_length,bends,length,area"];
const changes=["case,implementation,width,height,center_error,aligned_adjacent,adjacent,long_edge_bends,crossings,bends,length,decorations"];
function compareGeometry(name,version,g) {
  const [, , crossings, , bends,length]=metrics(g);
  const ranks=[...new Set(g.nodes.map(n=>n[1]))].sort((a,b)=>a-b);
  const rank=i=>ranks.indexOf(g.nodes[i][1]);
  const x=i=>g.nodes[i][0]+g.nodes[i][2]/2;
  let error="",aligned=0,adjacent=0,long=0;
  for(const [a,b,...p] of g.edges) {
    if(Math.abs(rank(a)-rank(b))===1) {
      adjacent++;
      if(Math.abs(x(a)-x(b))<1e-6)aligned++;
    } else if(Math.abs(rank(a)-rank(b))>1) {
      // A saved path may contain collinear waypoints.
      long+=metrics({...g,edges:[[a,b,...p]]})[4];
    }
  }
  if(name==="T07_tree"){
    error=0;
    for(let i=0;i<g.nodes.length;i++){
      const children=g.edges.filter(e=>e[0]===i).map(e=>x(e[1]));
      if(children.length)error=Math.max(error,Math.abs(x(i)-(Math.min(...children)+Math.max(...children))/2));
    }
  }
  changes.push([name,version,+g.width.toFixed(2),+g.height.toFixed(2),error,aligned,adjacent,long,crossings,bends,length,g.jumps?.length??0].join(","));
}
const index = ["# Layout comparison", "", "| Example | Topolayout | Pele 1.13 |", "|---|---|---|"];
for (const engine of ["topolayout", "pele"]) mkdirSync(join(out, engine), {recursive: true});
for (const [name, basename] of Object.entries(cases)) {
  const slug = basename.replace(/^\d+-/, "");
  const input = JSON.parse(readFileSync(new URL(`../../examples/input-json/${basename}.json`, import.meta.url)));
  const labels = input.nodes.map(n => n.id);
  const layout = JSON.parse(execFileSync(cli, ["layout"], {input: JSON.stringify(input)}));
  const other = input.edges?.some(e => e.source === e.target) ? null : reference(input, 1).layout;
  const g = numeric(name, input, layout);
  const p = other && numeric(name, input, other);
  const old = previous[name];
  if (g.groups.length) {
    g.colors = groupColors(g.groups, labels);
    if (p) p.colors = g.colors;
  }
  comparisons[name] = {topolayout: g, pele: p, previous: old, labels};
  if (old) {
    if (JSON.stringify(old.edges.map(e=>e.slice(0,2))) !== JSON.stringify(g.edges.map(e=>e.slice(0,2)))) throw Error("edge order changed");
    for (const [label,d] of [["7e0a6ea",old],["current",g],["Pele 1.13",p]]) compareGeometry(name,label,d);
  }
  const cells = [slug];
  for (const [engine, label, d] of [["topolayout","Topolayout",g],["pele","Pele 1.13",p]]) {
    if (!d) {
      cells.push("Self-loops require the Pele renderer");
      continue;
    }
    const stats = metrics(d);
    csv.push([name,label,...stats].join(","));
    d.bends = stats[4];
    const file = `${engine}/${slug}.svg`;
    const geometry = engine === "topolayout" ? layout : other;
    writeFileSync(join(out, file), render(geometry, `${label} · ${slug}`));
    cells.push(`![${label}](${file})`);
  }
  index.push(`| ${cells.join(" | ")} |`);
}
writeFileSync(join(out,"quality.csv"),csv.join("\n")+"\n");
writeFileSync(join(out,"alignment.csv"),changes.join("\n")+"\n");
writeFileSync(join(out,"comparison.md"),index.join("\n")+"\n");
if (process.argv[5]) writeFileSync(process.argv[5], JSON.stringify(comparisons));
