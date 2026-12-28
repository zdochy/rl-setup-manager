// Generates a detailed line-art snake (our own drawing). Usage: node snake-gen.mjs > snake.svg
const P=[[345,232],[300,244],[240,236],[190,214],[170,178],[196,146],[250,134],[292,112],[286,76],[246,58],[196,62],[160,86],[138,98]];
// Catmull-Rom sampling
function cr(p0,p1,p2,p3,t){const t2=t*t,t3=t2*t;return [0,1].map(i=>.5*((2*p1[i])+(-p0[i]+p2[i])*t+(2*p0[i]-5*p1[i]+4*p2[i]-p3[i])*t2+(-p0[i]+3*p1[i]-3*p2[i]+p3[i])*t3))}
const pts=[];for(let i=0;i<P.length-1;i++){const a=P[Math.max(i-1,0)],b=P[i],c=P[i+1],d=P[Math.min(i+2,P.length-1)];for(let s=0;s<24;s++)pts.push(cr(a,b,c,d,s/24))}pts.push(P[P.length-1]);
const n=pts.length;
const W=t=>{let b=2+14*Math.sin(Math.PI*t)**.7;if(t>.75)b=Math.max(b,7.5);return b};
const side=[],other=[],nor=[];
for(let i=0;i<n;i++){const a=pts[Math.max(i-1,0)],b=pts[Math.min(i+1,n-1)];let dx=b[0]-a[0],dy=b[1]-a[1];const l=Math.hypot(dx,dy)||1;dx/=l;dy/=l;nor.push([-dy,dx]);const w=W(i/(n-1));side.push([pts[i][0]+(-dy)*w,pts[i][1]+dx*w]);other.push([pts[i][0]-(-dy)*w,pts[i][1]-dx*w])}
const f=v=>v.toFixed(1);const poly=a=>a.map(p=>f(p[0])+" "+f(p[1])).join("L");
let o=`<svg xmlns="http://www.w3.org/2000/svg" width="380" height="280" viewBox="0 0 380 280" fill="none" stroke-linecap="round" stroke-linejoin="round">`;
o+=`<path d="M${poly(side)}L${poly(other.slice().reverse())}Z" fill="#1a1c1f" stroke="#6b7076" stroke-width="1.3"/>`;
// belly stripe (lighter plates) on one side: short ticks across the body
for(let i=4;i<n-6;i+=3){const t=i/(n-1),w=W(t);const [nx,ny]=nor[i];const x=pts[i][0],y=pts[i][1];
  o+=`<path d="M${f(x+nx*w)} ${f(y+ny*w)}Q${f(x+nx*w*.1-ny*2)} ${f(y+ny*w*.1+nx*2)} ${f(x-nx*w*.55)} ${f(y-ny*w*.55)}" stroke="#3a3d42" stroke-width="1"/>`}
// dorsal diamonds
for(let i=6;i<n-8;i+=6){const t=i/(n-1),w=W(t)*.5;const x=pts[i][0],y=pts[i][1];const a=pts[i-1],b=pts[i+1];const dx=b[0]-a[0],dy=b[1]-a[1];const l=Math.hypot(dx,dy);const ux=dx/l,uy=dy/l,vx=-uy,vy=ux;const L=4.6;
  o+=`<path d="M${f(x+ux*L)} ${f(y+uy*L)}L${f(x+vx*w)} ${f(y+vy*w)}L${f(x-ux*L)} ${f(y-uy*L)}L${f(x-vx*w)} ${f(y-vy*w)}Z" fill="#23262a" stroke="#8a8d91" stroke-width="1"/>`}
// scale dots along the edge
for(let i=3;i<n-8;i+=2){const w=W(i/(n-1));const [nx,ny]=nor[i];const x=pts[i][0],y=pts[i][1];o+=`<circle cx="${f(x+nx*w*.8)}" cy="${f(y+ny*w*.8)}" r=".8" fill="#4a4e53" stroke="none"/>`}
// head
const h=pts[n-1],h0=pts[n-6];let hx=h[0]-h0[0],hy=h[1]-h0[1];const hl=Math.hypot(hx,hy);hx/=hl;hy/=hl;const px=-hy,py=hx;
const R=(a,b)=>[h[0]+hx*a+px*b,h[1]+hy*a+py*b];
const hp=[R(-2,14),R(10,17),R(26,13),R(38,7),R(42,0),R(38,-7),R(26,-13),R(10,-17),R(-2,-14)];
o+=`<path d="M${poly(hp)}Z" fill="#1a1c1f" stroke="#9aa0a5" stroke-width="1.5"/>`;
// crown plates
const pl=(a,b,c,d)=>`<path d="M${poly([R(...a),R(...b),R(...c),R(...d)])}Z" fill="#23262a" stroke="#4a4e53" stroke-width="1"/>`;
o+=pl([6,0],[14,6],[24,0],[14,-6])+pl([24,0],[31,4],[38,0],[31,-4]);
// eyes, accent clay
const e1=R(22,9),e2=R(22,-9);o+=`<circle cx="${f(e1[0])}" cy="${f(e1[1])}" r="2.6" fill="#d48a76" stroke="none"/><circle cx="${f(e2[0])}" cy="${f(e2[1])}" r="2.6" fill="#d48a76" stroke="none"/>`;
// nostrils
for(const s of [3,-3]){const q=R(40,s);o+=`<circle cx="${f(q[0])}" cy="${f(q[1])}" r=".9" fill="#9aa0a5" stroke="none"/>`}
// forked tongue
const t0=R(43,0),t1=R(60,0),t2=R(70,6),t3=R(70,-6);o+=`<path d="M${f(t0[0])} ${f(t0[1])}L${f(t1[0])} ${f(t1[1])}L${f(t2[0])} ${f(t2[1])}M${f(t1[0])} ${f(t1[1])}L${f(t3[0])} ${f(t3[1])}" stroke="#d48a76" stroke-width="1.5"/>`;
o+=`</svg>`;console.log(o);
