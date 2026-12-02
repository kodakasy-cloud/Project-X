// Visual estimate only. Geometry is supplied by the authoritative Rust map.
function walkable(x, y) {
  const {width, height, radius, solids} = PX_MAP;
  return x >= radius && x <= width - radius && y >= radius && y <= height - radius
    && !solids.some(([l,t,r,b]) => x+radius>l && x-radius<r && y+radius>t && y-radius<b);
}
