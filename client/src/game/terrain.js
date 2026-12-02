function buildTerrain(W, H) {
  // Hand-authored layout. Texture variations are cosmetic, not world generation.
  const terrain = document.createElement('canvas');
  terrain.width = W; terrain.height = H;
  const t = terrain.getContext('2d');
  const rect = (x,y,w,h,c) => {t.fillStyle=c;t.fillRect(x,y,w,h);};
  rect(0,0,W,H,'#466842');
  for(let y=0;y<H;y+=16) for(let x=0;x<W;x+=16) {
    const n = ((x*31+y*17) ^ (x*y)) >>> 0;
    if(n%7===0) rect(x+3,y+5,3,2,'#668451');
    if(n%11===0) rect(x+8,y+9,2,3,'#35583b');
  }
  rect(0,416,W,72,'#a68a60');rect(592,140,96,640,'#a68a60');
  rect(0,426,W,4,'#b59b72');rect(0,478,W,4,'#88744f');
  rect(1000,0,136,H,'#3d7890');rect(992,0,8,H,'#87906b');rect(1136,0,8,H,'#87906b');
  for(let y=12;y<H;y+=32) rect(1020+(y%5)*12,y,28,2,'#6296a4');
  rect(984,416,168,72,'#8e6847');for(let x=984;x<1152;x+=12)rect(x,416,2,72,'#b68b58');
  function tree(x,y){rect(x-5,y+15,10,20,'#76573e');rect(x-24,y-20,48,42,'#244832');rect(x-18,y-28,36,46,'#315b3a');rect(x-12,y-23,22,18,'#52784a');}
  [[70,110],[154,172],[260,100],[350,190],[480,80],[770,90],[870,170],[80,690],[190,790],[360,700],[480,810],[800,750],[910,820],[1190,145],[1195,735]].forEach(p=>tree(...p));
  function house(x,y){rect(x+7,y+10,132,94,'#364837');rect(x,y+28,128,70,'#c0a278');rect(x-8,y,144,46,'#6e423b');rect(x-8,y+4,144,8,'#8c5547');rect(x+52,y+70,24,28,'#604737');rect(x+12,y+58,22,18,'#547787');rect(x+92,y+58,22,18,'#547787');}
  house(410,245);house(720,245);house(410,540);house(720,540);
  rect(614,438,52,28,'#77796b');rect(620,444,40,16,'#6790a0');
  return terrain;
}
