# Onyx snake, side view, rendered with Blender (our own model). Output: design/snake/onyx.png (transparent).
# Run: blender -b -P design/dirs/snake-blender.py
import bpy, bmesh, math, sys
from mathutils import Vector, Matrix

OUT = sys.argv[sys.argv.index("--")+1] if "--" in sys.argv else "C:/Users/matth/Documents/Code/rl-setup-manager/design/snake/onyx.png"
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene

def B(x, y, z):  # (x right, y up, z toward camera) -> blender (x, depth, up)
    return Vector((x, -z, y))

S = [(24,-3.8,2),(17,-3.6,3.6),(10,-2.6,4),(5,-3.6,2.6),(1.5,-3.9,0),(-1.8,-2.9,-1.6),(-3,-.4,-2.2),(0,1.4,-1.4),(3.6,1.2,.4),(5.2,-.5,1.8),(2.4,-1.5,3),(-1.4,-1.2,3.2),(-4.4,.2,2.4),(-5.8,2.4,1.5),(-6.4,3.9,1.2),(-7.6,5.0,1.1),(-9.2,5.5,1.1),(-11,5.35,1.1)]
P = [B(*p) for p in S]

def cr(p0,p1,p2,p3,t):
    t2=t*t; t3=t2*t
    return 0.5*((2*p1)+(-p0+p2)*t+(2*p0-5*p1+4*p2-p3)*t2+(-p0+3*p1-3*p2+p3)*t3)
dense=[]
for i in range(len(P)-1):
    a=P[max(i-1,0)]; b=P[i]; c=P[i+1]; d=P[min(i+2,len(P)-1)]
    for k in range(40): dense.append(cr(a,b,c,d,k/40))
dense.append(P[-1])
# resample by arclength
acc=[0.0]
for i in range(1,len(dense)): acc.append(acc[-1]+(dense[i]-dense[i-1]).length)
LEN=acc[-1]
def at(s):
    s=max(0,min(LEN,s))
    lo,hi=0,len(acc)-1
    while hi-lo>1:
        m=(lo+hi)//2
        if acc[m]<=s: lo=m
        else: hi=m
    u=(s-acc[lo])/max(acc[hi]-acc[lo],1e-9)
    return dense[lo].lerp(dense[hi],u)

HL=5.4                       # head length
TOT=LEN+HL
N=1100; SEG=64
def sm(a,b,t): 
    u=max(0,min(1,(t-a)/(b-a))); return u*u*(3-2*u)
def body_r(s):
    t=s/LEN
    r=0.82*(0.45+0.55*min(1,t*2.2)**.7)
    if t>.86: r=r+(0.52-r)*sm(.86,1.0,t)
    return r
HK=[(0,.52),(.10,.60),(.30,.98),(.55,.86),(.80,.55),(.95,.30),(1,.03)]
def head_r(t):
    for i in range(len(HK)-1):
        if t<=HK[i+1][0]:
            u=(t-HK[i][0])/(HK[i+1][0]-HK[i][0]); e=u*u*(3-2*u)
            return HK[i][1]+(HK[i+1][1]-HK[i][1])*e
    return .03
end=P[-1]
Tend=(P[-1]-at(LEN-.6)).normalized()
Tend=Vector((Tend.x,Tend.y,max(Tend.z,-.03)*0.2)).normalized()   # head looks along the body direction, kept level
Z=Vector((0,0,1))
def frame(T):
    S_=T.cross(Z)
    if S_.length<1e-4: S_=Vector((0,1,0))
    S_.normalize(); U=S_.cross(T).normalized()
    return U,S_
def centre(s):
    if s<=LEN: return at(s)
    return end+Tend*(s-LEN)
def tangent(s):
    if s>=LEN: return Tend
    return (at(min(s+.15,LEN))-at(max(s-.15,0))).normalized()

verts=[]; uvs=[]; faces=[]
for i in range(N+1):
    s=TOT*i/N
    c=centre(s); T=tangent(s); U,Sd=frame(T)
    if s<=LEN:
        rz=body_r(s); ry=rz*(1-.42*sm(LEN-3.6,LEN,s))
    else:
        t=(s-LEN)/HL; r=head_r(t)
        # smooth join: blend from neck radius
        rz=r; ry=r*(0.58+0.1*sm(.0,.4,t))
    for k in range(SEG+1):
        a=2*math.pi*k/SEG
        ca=math.cos(a); sa=math.sin(a)
        ryy=ry*(1+(0.12*sm(.0,.35,(s-LEN)/HL) if s>LEN and ca>0 else 0))   # brow ridge
        v=c+U*(ca*ryy)+Sd*(sa*rz)
        verts.append(v); uvs.append((s/TOT*TOT/1.0, k/SEG))
for i in range(N):
    for k in range(SEG):
        a=i*(SEG+1)+k; b=a+SEG+1
        faces.append((a,b,b+1,a+1))
mesh=bpy.data.meshes.new("snake"); 
# merge seam by building without wrap duplicates: simple approach keeps seam, fine for subsurf
mesh.from_pydata([tuple(v) for v in verts],[],faces)
mesh.update()
uvl=mesh.uv_layers.new(name="UVMap")
for poly in mesh.polygons:
    for li,vi in zip(poly.loop_indices,poly.vertices):
        uvl.data[li].uv=uvs[vi]
obj=bpy.data.objects.new("snake",mesh); sc.collection.objects.link(obj)
for p in mesh.polygons: p.use_smooth=True
sub=obj.modifiers.new("sub","SUBSURF"); sub.levels=1; sub.render_levels=1

# ---- materials
def mat_body():
    m=bpy.data.materials.new("onyx"); m.use_nodes=True; nt=m.node_tree; nt.nodes.clear()
    out=nt.nodes.new("ShaderNodeOutputMaterial"); bsdf=nt.nodes.new("ShaderNodeBsdfPrincipled")
    uv=nt.nodes.new("ShaderNodeUVMap"); uv.uv_map="UVMap"
    mp=nt.nodes.new("ShaderNodeMapping"); mp.inputs["Scale"].default_value=(4.4,23,1); mp.inputs["Rotation"].default_value=(0,0,math.radians(45))
    vo=nt.nodes.new("ShaderNodeTexVoronoi"); vo.feature="DISTANCE_TO_EDGE"; vo.inputs["Scale"].default_value=1.0
    vo.inputs["Randomness"].default_value=0.12
    ramp=nt.nodes.new("ShaderNodeValToRGB"); ramp.color_ramp.elements[0].position=0.0; ramp.color_ramp.elements[1].position=0.14
    bump=nt.nodes.new("ShaderNodeBump"); bump.inputs["Strength"].default_value=.55; bump.inputs["Distance"].default_value=.018
    bsdf.inputs["Base Color"].default_value=(0.006,0.006,0.008,1)
    bsdf.inputs["Roughness"].default_value=.34
    for n,v in (("Coat Weight",1.0),("Coat Roughness",.12),("Specular IOR Level",.5),("Metallic",0.0)):
        if n in bsdf.inputs: bsdf.inputs[n].default_value=v
    nt.links.new(uv.outputs["UV"],mp.inputs["Vector"]); nt.links.new(mp.outputs["Vector"],vo.inputs["Vector"])
    nt.links.new(vo.outputs["Distance"],ramp.inputs["Fac"]); nt.links.new(ramp.outputs["Color"],bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"],bsdf.inputs["Normal"]); nt.links.new(bsdf.outputs["BSDF"],out.inputs["Surface"])
    return m
LINE = "--line" in sys.argv
def mat_lines():
    m=bpy.data.materials.new("lines"); m.use_nodes=True; nt=m.node_tree; nt.nodes.clear()
    out=nt.nodes.new("ShaderNodeOutputMaterial"); em=nt.nodes.new("ShaderNodeEmission")
    uv=nt.nodes.new("ShaderNodeUVMap"); uv.uv_map="UVMap"
    mp=nt.nodes.new("ShaderNodeMapping"); mp.inputs["Scale"].default_value=(0.2,1,1)
    no=nt.nodes.new("ShaderNodeTexNoise"); no.inputs["Scale"].default_value=1.2; no.inputs["Detail"].default_value=0.0
    ad=nt.nodes.new("ShaderNodeVectorMath"); ad.operation="ADD"
    sk=nt.nodes.new("ShaderNodeVectorMath"); sk.operation="SCALE"; sk.inputs["Scale"].default_value=0.012
    wv=nt.nodes.new("ShaderNodeTexWave"); wv.wave_type="BANDS"; wv.bands_direction="X"
    ramp=nt.nodes.new("ShaderNodeValToRGB"); ramp.color_ramp.elements[0].position=.978; ramp.color_ramp.elements[1].position=.992; ramp.color_ramp.elements[0].color=(0.012,0.012,0.015,1)
    L=nt.links.new
    L(uv.outputs["UV"],mp.inputs["Vector"]); L(uv.outputs["UV"],no.inputs["Vector"])
    L(no.outputs["Color"],sk.inputs[0]); L(mp.outputs["Vector"],ad.inputs[0]); L(sk.outputs["Vector"],ad.inputs[1])
    L(ad.outputs["Vector"],wv.inputs["Vector"]); L(wv.outputs["Fac"],ramp.inputs["Fac"])
    # light shading: lines are bright on the lit side, grey in shadow
    df=nt.nodes.new("ShaderNodeBsdfDiffuse"); sr=nt.nodes.new("ShaderNodeShaderToRGB")
    sh=nt.nodes.new("ShaderNodeMapRange"); sh.inputs["From Min"].default_value=0.0; sh.inputs["From Max"].default_value=0.6; sh.inputs["To Min"].default_value=0.28; sh.inputs["To Max"].default_value=1.0; sh.clamp=True
    mul=nt.nodes.new("ShaderNodeMix"); mul.data_type="RGBA"; mul.blend_type="MULTIPLY"; mul.inputs["Factor"].default_value=1.0
    # fine cross lines (around the body) to read as scales
    mp2=nt.nodes.new("ShaderNodeMapping"); mp2.inputs["Scale"].default_value=(1,9.0,1)
    wv2=nt.nodes.new("ShaderNodeTexWave"); wv2.wave_type="BANDS"; wv2.bands_direction="Y"
    r2=nt.nodes.new("ShaderNodeValToRGB"); r2.color_ramp.elements[0].position=.90; r2.color_ramp.elements[1].position=.95
    mx=nt.nodes.new("ShaderNodeMix"); mx.data_type="RGBA"; mx.blend_type="ADD"; mx.inputs["Factor"].default_value=0.0
    L(uv.outputs["UV"],mp2.inputs["Vector"]); L(mp2.outputs["Vector"],wv2.inputs["Vector"]); L(wv2.outputs["Fac"],r2.inputs["Fac"])
    L(ramp.outputs["Color"],mx.inputs["A"]); L(r2.outputs["Color"],mx.inputs["B"])
    L(df.outputs["BSDF"],sr.inputs["Shader"]); L(sr.outputs["Color"],sh.inputs["Value"])
    L(mx.outputs["Result"],mul.inputs["A"]); L(sh.outputs["Result"],mul.inputs["B"])
    L(mul.outputs["Result"],em.inputs["Color"]); L(em.outputs["Emission"],out.inputs["Surface"])
    return m
obj.data.materials.append(mat_lines() if LINE else mat_body())

# ---- eyes (clay), nostrils, tongue
def glow(name,col,strength):
    m=bpy.data.materials.new(name); m.use_nodes=True; nt=m.node_tree; nt.nodes.clear()
    out=nt.nodes.new("ShaderNodeOutputMaterial"); e=nt.nodes.new("ShaderNodeEmission"); e.inputs["Color"].default_value=col; e.inputs["Strength"].default_value=strength
    nt.links.new(e.outputs["Emission"],out.inputs["Surface"]); return m
clay=(0.85,0.22,0.10,1)
Hu,Hs=frame(Tend)
def hp(t,up,side): # point on the head: t along head, offsets in radius units
    s=LEN+HL*t; c=centre(s); r=head_r(t)
    return c+Hu*(up*r*.58)+Hs*(side*r)
for sd in (1,-1):
    pos=hp(.52,.42,.88*sd)
    bpy.ops.mesh.primitive_uv_sphere_add(radius=.19,segments=32,ring_count=16,location=pos); e=bpy.context.object
    e.scale=(1.0,.7,1.0); e.data.materials.append(glow("eye",clay,1.6)); bpy.ops.object.shade_smooth()
    # slit pupil
    bpy.ops.mesh.primitive_uv_sphere_add(radius=.19,segments=24,ring_count=12,location=pos+Hs*sd*.13+Hu*0.0); p=bpy.context.object
    p.scale=(.28,.10,.95); p.data.materials.append(glow("pupil",(0,0,0,1),0))
    p.rotation_euler=(0,0,0)
# tongue (forked), a bezier curve with bevel
def tube(pts,rad,mat,name):
    cu=bpy.data.curves.new(name,"CURVE"); cu.dimensions="3D"; cu.bevel_depth=rad; cu.bevel_resolution=6
    sp=cu.splines.new("POLY"); sp.points.add(len(pts)-1)
    for i,p in enumerate(pts): sp.points[i].co=(p.x,p.y,p.z,1)
    o=bpy.data.objects.new(name,cu); sc.collection.objects.link(o); o.data.materials.append(mat); return o
tm=glow("tongue",clay,1.2)
tip=centre(LEN+HL)+Hu*(-.04)
fw=Tend
tube([tip,tip+fw*.6+Hu*(-.04),tip+fw*1.1],.05,tm,"t0")
base=tip+fw*1.1
for sd in (1,-1): tube([base,base+fw*.4+Hs*sd*.12,base+fw*.8+Hs*sd*.3+Hu*.03],.038,tm,"t%d"%sd)
# nostrils
for sd in (1,-1):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=.05,location=hp(.93,.5,.55*sd)); n=bpy.context.object; n.data.materials.append(glow("nos",(0,0,0,1),0))

if LINE:
    white=glow("fang",(1,1,1,1),1.0)
    for sd in (1,-1):
        p0=hp(.80,-.78,.38*sd)
        bpy.ops.mesh.primitive_cone_add(vertices=24,radius1=.085,radius2=.0,depth=.62,location=p0+Vector((0,0,-.30)),rotation=(math.pi,0,0)); f=bpy.context.object
        f.data.materials.append(white); bpy.ops.object.shade_smooth()
# ---- world + lights
w=bpy.data.worlds.new("w"); sc.world=w; w.use_nodes=True; bg=w.node_tree.nodes["Background"]; bg.inputs["Color"].default_value=(.006,.007,.009,1); bg.inputs["Strength"].default_value=1
def area(name,loc,target,energy,size,col=(1,1,1)):
    d=bpy.data.lights.new(name,"AREA"); d.energy=energy; d.size=size; d.color=col
    o=bpy.data.objects.new(name,d); o.location=loc; sc.collection.objects.link(o)
    tr=o.constraints.new("TRACK_TO"); tr.track_axis="TRACK_NEGATIVE_Z"; tr.up_axis="UP_Y"
    t=bpy.data.objects.new(name+"T",None); t.location=target; sc.collection.objects.link(t); tr.target=t
    return o
tgt=Vector((-6.2,0,1))
area("key",Vector((-10,-14,14)),tgt,3200,6)
area("rim",Vector((14,8,6)),tgt,6500,5,(.75,.85,1))
area("top",Vector((-3,-2,16)),tgt,1800,8)
area("fill",Vector((-2,-16,-6)),tgt,500,10,(1,.7,.6))
# ---- camera
cd=bpy.data.cameras.new("cam"); cd.sensor_fit="VERTICAL"; cd.sensor_height=24; cd.angle_y=math.radians(34)
cam=bpy.data.objects.new("cam",cd); cam.location=Vector((-6.2,-23,2.2)); sc.collection.objects.link(cam); sc.camera=cam
tr=cam.constraints.new("TRACK_TO"); tr.track_axis="TRACK_NEGATIVE_Z"; tr.up_axis="UP_Y"
tt=bpy.data.objects.new("ct",None); tt.location=Vector((-6.2,0,1.0)); sc.collection.objects.link(tt); tr.target=tt
# ---- render
if LINE:
    sc.render.engine="BLENDER_EEVEE"
    sc.render.use_freestyle=True; vl=bpy.context.view_layer; vl.use_freestyle=True
    ls=vl.freestyle_settings.linesets.new("l") if len(vl.freestyle_settings.linesets)==0 else vl.freestyle_settings.linesets[0]
    if ls.linestyle is None: ls.linestyle=bpy.data.linestyles.new("w")
    ls.linestyle.color=(1,1,1); ls.linestyle.thickness=1.6
    ls.select_silhouette=True; ls.select_border=True; ls.select_crease=False
else:
    sc.render.engine="CYCLES"
sc.cycles.samples=int(sys.argv[sys.argv.index("--samples")+1]) if "--samples" in sys.argv else 96
sc.cycles.use_denoising=not LINE; sc.cycles.device="CPU"
sc.render.resolution_x=1800; sc.render.resolution_y=864; sc.render.film_transparent=True
sc.render.image_settings.file_format="PNG"; sc.render.image_settings.color_mode="RGBA"
sc.view_settings.view_transform="Filmic" if "Filmic" in [x.identifier for x in bpy.types.ColorManagedViewSettings.bl_rna.properties["view_transform"].enum_items] else "Standard"
sc.render.filepath=OUT
bpy.ops.render.render(write_still=True)
print("DONE",OUT)
