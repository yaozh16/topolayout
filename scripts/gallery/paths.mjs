// Keep the same clearance as LayoutResult::rounded_corners in the Rust SDK.
export function cornerObstacles(nodes, jumps) {
  return nodes.concat(jumps.map(({ center: [x, y], radius: r, side, style }) => {
    const back = style === "gap" ? r : 1;
    const vertical = side === "left" || side === "right";
    return {
      x: x - (side === "right" ? back : r),
      y: y - (side === "bottom" ? back : r),
      width: vertical ? r + back : 2 * r,
      height: vertical ? 2 * r : r + back,
    };
  }));
}

function bend([ax, ay], [x, y], [bx, by], obstacles) {
  const horizontal = ay === y && x === bx;
  if (!horizontal && !(ax === x && y === by)) return;
  const dx = bx - ax, dy = by - ay;
  for (let r = Math.min(8, Math.abs(dx) / 2, Math.abs(dy) / 2); r >= 1; r /= 2) {
    const rx = Math.sign(dx) * r, ry = Math.sign(dy) * r;
    const a = horizontal ? [x - rx, y] : [x, y - ry];
    const b = horizontal ? [x, y + ry] : [x + rx, y];
    const left = Math.min(a[0], b[0]), top = Math.min(a[1], b[1]);
    if (obstacles.some(box => left < box.x + box.width && left + r > box.x
        && top < box.y + box.height && top + r > box.y)) continue;
    const sweep = Number((rx * ry > 0) === horizontal);
    return ` L${a} A${r} ${r} 0 0 ${sweep} ${b}`;
  }
}

// Paint only the crossing halos last, independent of edge insertion order.
export function decoratedPath(points, jumps, obstacles = cornerObstacles([], jumps)) {
  let d = "M" + points[0], caps = "", next = 0;
  for (let i = 0; i + 1 < points.length; i++) {
    const [x,y] = points[i], [u,v] = points[i+1];
    const dx = Math.sign(u-x), dy = Math.sign(v-y);
    while (jumps[next]?.segment === i) {
      const {center:[cx,cy], radius:r, side, style} = jumps[next++];
      const a = [cx-r*dx,cy-r*dy], b = [cx+r*dx,cy+r*dy];
      d += " L"+a;
      if (style === "gap") {
        d += " M"+b;
      } else {
        const sweep = dx ? (dx>0)===(side==="top") : (dy>0)===(side==="right");
        const arc = " A"+r+" "+r+" 0 0 "+Number(sweep)+" "+b;
        d += arc;
        caps += "M"+a+arc;
      }
    }
    const corner = points[i+2] && bend(points[i], points[i+1], points[i+2], obstacles);
    d += corner ?? " L"+points[i+1];
  }
  return {d,caps};
}
