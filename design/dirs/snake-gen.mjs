// Onyx snake artwork (our own drawing), side view, entering from the right.
// Usage: node snake-gen.mjs > snake.svg
const f=v=>v.toFixed(1);
function cr(p0,p1,p2,p3,t){const t2=t*t,t3=t2*t;return [0,1].map(i=>.5*((2*p1[i])+(-p0[i]+p2[i])*t+(2*p0[i]-5*p1[i]+4*p2[i]-p3[i])*t2+(-p0[i]+3*p1[i]-3*p2[i]+p3[i])*t3))}
function spline(P,k=16){const o=[];for(let i=0;i<P.length-1;i++){const a=P[Math.max(i-1,0)],b=P[i],c=P[i+1],d=P[Math.min(i+2,P.length-1)];for(let s=0;s<k;s++)o.push(cr(a,b,c,d,s/k))}o.push(P[P.length-1]);return o}
const L=[-.55,-.83]; // light from upper left
function snake(P,scale,opacity,head=true){
  const pts=spline(P,18),n=pts.length;
  const W=t=>scale*(t<.12?15+5*t/.12:20)*(t>.8?(1-(t-.8)/.2*.5):1);
  const nor=[],tan=[];
  for(let i=0;i<n;i++){const a=pts[Math.max(i-1,0)],b=pts[Math.min(i+1,n-1)];let dx=b[0]-a[0],dy=b[1]-a[1];const l=Math.hypot(dx,dy)||1;dx/=l;dy/=l;tan.push([dx,dy]);nor.push([-dy,dx])}
  let o=`<g opacity="${opacity}" fill="none" stroke-linecap="round" stroke-linejoin="round">`;
  const seg=(i,off,wf,col,op=1)=>{const w=W(i/(n-1));const [nx,ny]=nor[i];const d=(nx*L[0]+ny*L[1]);const a=pts[i],b=pts[Math.min(i+1,n-1)];const sh=off*w*d;return `<path d="M${f(a[0]+nx*sh)} ${f(a[1]+ny*sh)}L${f(b[0]+nx*sh)} ${f(b[1]+ny*sh)}" stroke="${col}" stroke-width="${f(w*wf)}" ${op<1?`stroke-opacity="${op}"`:""}/>`};
  // layers: rim, base, mid, highlight, specular
  for(let i=0;i<n-1;i++)o+=seg(i,0,2.2,"#3a3d43");
  for(let i=0;i<n-1;i++)o+=seg(i,0,2.0,"#08090b");
  for(let i=0;i<n-1;i++)o+=seg(i,.18,1.5,"#121418");
  for(let i=0;i<n-1;i++)o+=seg(i,.38,.8,"#22262c");
  for(let i=0;i<n-1;i++)o+=seg(i,.52,.26,"#7b818a",.8);
  // belly plates on the lower edge, scales as chevrons
  for(let i=3;i<n-8;i+=2){const t=i/(n-1),w=W(t);const [nx,ny]=nor[i];const s=ny>0?1:-1; // side facing down
    const x=pts[i][0],y=pts[i][1],[tx,ty]=tan[i];
    const ex=x+nx*s*w*.98,ey=y+ny*s*w*.98,ix=x+nx*s*w*.5,iy=y+ny*s*w*.5;
    o+=`<path d="M${f(ex)} ${f(ey)}L${f(ix)} ${f(iy)}" stroke="#2e3238" stroke-width="1.1"/>`;
    // dorsal chevron scales (pointing back along the body)
    for(const k of [-.55,0,.55]){const cx=x+nx*s*-w*k*.9,cy=y+ny*s*-w*k*.9;const r=w*.32;
      o+=`<path d="M${f(cx-nx*s*-r*.0+nx*r)} ${f(cy+ny*r)}Q${f(cx-tx*r*1.1)} ${f(cy-ty*r*1.1)} ${f(cx-nx*r)} ${f(cy-ny*r)}" stroke="#2a2e34" stroke-width=".8" stroke-opacity=".9"/>`}}
  // dorsal ridge glints
  for(let i=6;i<n-10;i+=5){const w=W(i/(n-1));const [nx,ny]=nor[i];const d=(nx*L[0]+ny*L[1]);const sh=.52*w*d;const x=pts[i][0]+nx*sh,y=pts[i][1]+ny*sh;o+=`<circle cx="${f(x)}" cy="${f(y)}" r=".9" fill="#aab0b8" stroke="none" opacity=".55"/>`}
  if(head){const h=pts[n-1],[tx,ty]=tan[n-1];
    // local frame: forward = tangent bent toward the left, up = screen up
    let fx=tx*.8-.35,fy=ty*.8-.1;const fl=Math.hypot(fx,fy);fx/=fl;fy/=fl;let ux=fy,uy=-fx;if(uy>0){ux=-ux;uy=-uy}
    const hs=scale*1.5;const R=(a,b)=>[h[0]+(fx*a+ux*b)*hs,h[1]+(fy*a+uy*b)*hs];
    const outline=[[-6,9],[6,13],[20,13],[34,9],[46,4],[52,-1],[47,-5],[36,-7],[22,-10],[8,-12],[-6,-9]].map(p=>R(...p));
    const ring=[];for(let i=0;i<outline.length;i++){const a=outline[(i+outline.length-1)%outline.length],b=outline[i],c=outline[(i+1)%outline.length],d=outline[(i+2)%outline.length];for(let s=0;s<6;s++)ring.push(cr(a,b,c,d,s/6))}
    const path="M"+ring.map(p=>f(p[0])+" "+f(p[1])).join("L")+"Z";
    o+=`<path d="${path}" fill="#08090b" stroke="#3a3d43" stroke-width="1.6"/>`;
    const crown=[[-2,10],[10,12.5],[24,11],[38,6.5],[49,1]].map(p=>R(...p));
    o+=`<path d="M${crown.map(p=>f(p[0])+" "+f(p[1])).join("L")}" stroke="#2a2e34" stroke-width="3.2"/><path d="M${crown.map(p=>f(p[0])+" "+f(p[1])).join("L")}" stroke="#7b818a" stroke-width=".9" opacity=".8"/>`;
    // mouth line
    const m=[[52,-1],[40,-4],[26,-6],[12,-7]].map(p=>R(...p));o+=`<path d="M${m.map(p=>f(p[0])+" "+f(p[1])).join("L")}" stroke="#2b2f35" stroke-width="1.1"/>`;
    // head plates
    for(const [a,b,c,d] of [[[6,9],[14,11],[22,8],[14,5]],[[22,8],[32,8],[38,5],[30,3]],[[16,-2],[26,-3],[34,-5],[24,-6]]]){const q=[a,b,c,d].map(p=>R(...p));o+=`<path d="M${q.map(p=>f(p[0])+" "+f(p[1])).join("L")}Z" stroke="#2e3238" stroke-width=".8"/>`}
    // eye (clay), slit pupil, glint
    const e=R(30,4.5);o+=`<ellipse cx="${f(e[0])}" cy="${f(e[1])}" rx="${f(3.6*hs)}" ry="${f(3.1*hs)}" fill="#d48a76" stroke="#08090b" stroke-width="1"/><ellipse cx="${f(e[0])}" cy="${f(e[1])}" rx="${f(.9*hs)}" ry="${f(2.7*hs)}" fill="#08090b" stroke="none"/><circle cx="${f(e[0]-1)}" cy="${f(e[1]-1.2)}" r=".7" fill="#fff" stroke="none" opacity=".8"/>`;
    const nn=R(47,1.5);o+=`<circle cx="${f(nn[0])}" cy="${f(nn[1])}" r="1" fill="#2e3238" stroke="none"/>`;
    // tongue
    const t0=R(52,-1.5),t1=R(66,-3),t2=R(78,-8),t3=R(78,2);o+=`<path d="M${f(t0[0])} ${f(t0[1])}Q${f((t0[0]+t1[0])/2)} ${f((t0[1]+t1[1])/2+2)} ${f(t1[0])} ${f(t1[1])}L${f(t2[0])} ${f(t2[1])}M${f(t1[0])} ${f(t1[1])}L${f(t3[0])} ${f(t3[1])}" stroke="#d48a76" stroke-width="1.5"/>`;
  }
  return o+`</g>`;
}
const back=[[760,120],[700,92],[650,116],[600,150],[550,160],[510,130],[490,90],[450,64]];
const main=[[760,236],[690,196],[620,232],[550,258],[480,226],[440,170],[410,120],[370,92],[326,102],[300,140],[270,150],[236,128],[214,92]];
let o=`<svg xmlns="http://www.w3.org/2000/svg" width="720" height="280" viewBox="0 0 720 280">`;
o+=snake(back,.6,.5)+snake(main,1,1);
o+=`</svg>`;console.log(o);
