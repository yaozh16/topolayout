// Draw a single CLI layout in its original coordinates, including groups and line jumps.
import { cornerObstacles, decoratedPath } from "./paths.mjs";

const escape = text => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
const palette = ["#007e73", "#3866b1", "#8053a3", "#be622e"];

function groupFrames(groups) {
  // Draw parents first so their fill does not cover nested groups.
  return [...groups].sort((a, b) => b.width * b.height - a.width * a.height)
    .map(({ id, text = id, x, y, width, height }, i) => {
      const color = palette[i % palette.length];
      const size = Math.min(11, Math.max(1, width - 16) / Math.max(1, 0.72 * text.length));
      return `<g fill="${color}">
  <rect x="${x}" y="${y}" width="${width}" height="${height}" rx="10" fill-opacity=".05" stroke="${color}" stroke-opacity=".55"/>
  <text x="${x + 8}" y="${y + 12}" font-size="${size}" font-weight="bold">${escape(text)}</text>
</g>`;
    });
}

function regions(view) {
  return (view?.regions ?? []).flatMap(({ id, areas }, i) => {
    const color = palette[(i + 2) % palette.length];
    return areas.map(({ x, y, width, height }) =>
      `<rect x="${x}" y="${y}" width="${width}" height="${height}" rx="8" fill="${color}" fill-opacity=".14" stroke="${color}" stroke-dasharray="4 3"><title>${escape(id)}</title></rect>`);
  });
}

function routes(nodes, edges, jumps = []) {
  const names = new Map();
  for (const { id, text } of nodes) if (text !== undefined) names.set(id, text);
  const bridges = [];
  const obstacles = cornerObstacles(nodes, jumps);
  const paths = edges.map(({ id, source, target, points }) => {
    const { d, caps } = decoratedPath(points, jumps.filter(j => j.edge === id), obstacles);
    if (caps) bridges.push(caps);
    return `<path d="${d}" marker-end="url(#arrow)"><title>${escape(names.get(source) ?? source)} → ${escape(names.get(target) ?? target)}</title></path>`;
  });
  // A white halo hides the crossing line beneath each arc.
  if (bridges.length) {
    const d = bridges.join(" ");
    paths.push(`<path d="${d}" stroke="white" stroke-width="6"/>`, `<path d="${d}"/>`);
  }
  return ['<g fill="none" stroke="#325877" stroke-width="1.8" stroke-linejoin="round">', ...paths, "</g>"];
}

function edgeLabels(edges) {
  return edges.flatMap(({ label }) => {
    if (!label) return [];
    const { x, y, width, height, text, leader } = label;
    const parts = [];
    if (leader) {
      const [[a, b], [u, v]] = leader;
      parts.push(`<path d="M${a} ${b} L${u} ${v}" stroke="#70859a" stroke-dasharray="3 2"/><circle cx="${a}" cy="${b}" r="2.5" fill="#325877"/>`);
    }
    const scale = Math.min(1, height / (text.length * 19));
    const top = y + (height - text.length * 19 * scale) / 2;
    text.forEach((line, i) => {
      const baseline = top + (15 + i * 19) * scale;
      parts.push(`<text x="${x + width / 2}" y="${baseline}" text-anchor="middle" font-size="${14 * scale}" fill="#243851" xml:space="preserve">${escape(line)}</text>`);
    });
    return parts;
  });
}

function nodeBoxes(nodes, edges) {
  const incoming = new Set(edges.map(e => e.target));
  const outgoing = new Set(edges.map(e => e.source));
  return nodes.map(({ id, text = id, x, y, width, height }) => {
    const color = !incoming.has(id) ? palette[0] : outgoing.has(id) ? palette[1] : palette[2];
    const size = Math.min(15, (width - 10) / Math.max(1, 0.68 * text.length));
    return `<g transform="translate(${x} ${y})">
  <rect width="${width}" height="${height}" rx="7" fill="white"/>
  <rect width="${width}" height="${height}" rx="7" fill="${color}" fill-opacity=".08" stroke="${color}" stroke-width="1.6"/>
  <text x="${width / 2}" y="${height / 2 + size * 0.34}" text-anchor="middle" font-size="${size}" font-weight="600">${escape(text)}</text>
</g>`;
  });
}

export function render(layout, title) {
  const { width, height, nodes, edges, groups, jumps, view } = layout;
  const w = Math.max(160, width + 48), h = Math.max(88, height + 48);
  const drawing = nodes.length || groups.length
    ? [...groupFrames(groups), ...regions(view), ...routes(nodes, edges, jumps), ...nodeBoxes(nodes, edges), ...edgeLabels(edges)]
    : ['<text text-anchor="middle" y="5" fill="#587086">Empty graph</text>'];
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-labelledby="title" font-family="DejaVu Sans, sans-serif" fill="#14334b">`,
    `<title id="title">${escape(title)}</title>`,
    '<defs><marker id="arrow" markerWidth="8" markerHeight="8" refX="8" refY="4" markerUnits="userSpaceOnUse" orient="auto"><path d="M0 0L8 4L0 8Z" fill="#325877"/></marker></defs>',
    '<rect width="100%" height="100%" fill="#fff" rx="12"/>',
    `<g transform="translate(${(w - width) / 2} ${(h - height) / 2})">`,
    ...drawing, "</g>", "</svg>", "",
  ].join("\n");
}
