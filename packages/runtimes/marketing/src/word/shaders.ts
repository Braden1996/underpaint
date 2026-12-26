import { LINE } from "../line/line.ts";

/** Where a point of the model is, for every program here. A flat mesh and the letters share it. */
export const PLACE = `in vec3 position;in vec3 normal;
uniform mat4 projectionMatrix,viewMatrix;
out vec3 place;out vec3 facing;
void main(){place=position;facing=normal;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}`;

/**
 * What both materials need. The letters stand on a table at z = 0 and are `HIGH` high. All pictures lie over them in one flat
 * projection, and `shape` holds how far each place is from the edge of a letter: below 0 is inside.
 */
export const COMMON = `precision highp float;
in vec3 place;in vec3 facing;out vec4 paint;
uniform vec3 cameraPosition;uniform sampler2D shape;uniform float time;
const float PI=3.14159265,HIGH=.149,UNIT=.62;
vec2 flat_(vec2 p){return vec2((p.x+2.3)/4.6,(p.y+.95)/1.9);}
float edgeAt(vec2 p){float e=textureLod(shape,flat_(p),0.).r*2.-1.;return sign(e)*e*e*.3;}
float chance(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float grain(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);float a=0.;
 for(int k=0;k<8;k++){vec3 o=vec3(k&1,(k>>1)&1,k>>2);vec3 w=mix(1.-f,f,o);a+=w.x*w.y*w.z*chance(i.xy+o.xy+(i.z+o.z)*17.13);}return a;}
// The same grain on a flat cut through it, for half the work.
float grain(vec2 p,float cut){vec2 i=floor(p)+cut*17.13,f=fract(p);f=f*f*(3.-2.*f);
 return mix(mix(chance(i),chance(i+vec2(1.,0.)),f.x),mix(chance(i+vec2(0.,1.)),chance(i+1.),f.x),f.y);}
// The light that a flat lamp sends to a place, after Lambert. The four sides of the lamp are walked round once.
float side(vec3 a,vec3 b){float c=clamp(dot(a,b),-.9999,.9999);return cross(a,b).z*acos(c)/sqrt(1.-c*c);}
float reaches(vec3 p,vec3 n,vec3 m,vec3 r,vec3 u){
 vec3 t=normalize(abs(n.y)<.9?cross(vec3(0.,1.,0.),n):cross(vec3(1.,0.,0.),n));mat3 to=transpose(mat3(t,cross(n,t),n));
 vec3 a=normalize(to*(m-r-u-p)),b=normalize(to*(m+r-u-p)),c=normalize(to*(m+r+u-p)),d=normalize(to*(m-r+u-p));
 float whole=(side(a,b)+side(b,c)+side(c,d)+side(d,a))*.5;
 // A lamp that is partly under the horizon of the place.
 float over=smoothstep(-.25,.25,normalize(to*(m-p)).z);
 return max(whole,0.)*over;}
// How much of a lamp the letters leave free, on a walk from the place towards it.
float freeOf(vec3 p,vec3 m,float wide){vec3 to=normalize(m-p);float open=1.;
 float far=min((HIGH-p.z)/max(to.z,.02),.9);if(far<=0.)return 1.;
 // Most of the table is so far from every letter that the walk would meet nothing.
 float start=edgeAt(p.xy);if(start-far*length(to.xy)>wide*far+.02)return 1.;
 // Every dot starts a little further on than the one beside it, and the camera melts that together.
 float step_=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
 float own=min(start,0.);
 for(int i=0;i<16;i++){float s=(float(i)+step_)/16.;float t=.004+far*s*sqrt(s);vec3 q=p+to*t;float at=edgeAt(q.xy);
  if(at>.05&&at-(far-t)*length(to.xy)>wide*far+.02)break;
  float d=max(own<0.?at-own*exp(-t*30.):at,q.z-HIGH);open=min(open,.5+.5*d/(wide*t+.012));if(open<0.)break;}
 open=clamp(open,0.,1.);return open*open*(3.-2.*open);}
`;

/**
 * The clay, with every thumb and tool that was in it, and the table under it. Whoever uses it says how much of a lamp and
 * of the sky a place sees (`openAt`, `skyAt`), and where the marks of the hand lie (`marksAt`).
 */
export const CLAY_LOOK = `
uniform sampler2D marks,tone,rough;
uniform float isTable;uniform vec2 key;
uniform vec3 middle[4],right[4],up[4],glow[4];
float ggx(float a,float h){float d=h*h*(a*a-1.)+1.;return a*a/(PI*d*d);}
vec3 clayAt(vec3 place,vec3 n){
 // The light on the table ends here, and what is dark needs no work.
 float room=isTable>.5?smoothstep(1.,.05,length(place.xy/vec2(2.5,1.12))):1.;
 if(room<=0.)return vec3(0.);
 vec2 uv=marksAt(place);vec3 v=normalize(cameraPosition-place);
 vec3 colour;float r,free=skyAt(place,n);
 if(isTable>.5){
  // The skin of the table: fine leather.
  vec2 q=place.xy*vec2(98.,112.);float e=.6;
  float h=grain(q,1.)+.5*grain(q*2.1,2.);
  float hx=grain(q+vec2(e,0.),1.)+.5*grain((q+vec2(e,0.))*2.1,2.),hy=grain(q+vec2(0.,e),1.)+.5*grain((q+vec2(0.,e))*2.1,2.);
  n=normalize(vec3((h-hx)*.3,(h-hy)*.3,1.));
  float patch_=grain(place.xy*3.,4.);
  colour=vec3(.022,.021,.021)*(.8+.5*patch_);r=.52+.1*patch_;
 }else{
  float top=smoothstep(.35,.85,n.z);
  vec3 m=texture(marks,uv).xyz*2.-1.;
  n=normalize(n+vec3(m.xy/max(m.z,.2)*2.1*top,0.));
  // The sides, where the flat pictures would be stretched.
  float s=74.;vec3 g=top<1.?vec3(grain(place*s),grain(place*s+31.),grain(place*s+67.))-.5:vec3(0.),g2=vec3(grain(place*s*3.1),grain(place*s*3.1+31.),grain(place*s*3.1+67.))-.5;
  n=normalize(n+(g*.42+g2*.26)*(1.-top)+g2*.13);
  float worn=dot(texture(tone,uv).rgb,vec3(.3333));
  colour=mix(vec3(.30,.292,.282),pow(vec3(worn),vec3(2.2))*vec3(1.02,1.,.965),top)*(.93+.14*grain(place*160.));
  r=mix(.62,texture(rough,uv).r,top);
  free=mix(mix(.25,.75,clamp(place.z/HIGH,0.,1.)),free,top);
 }
 vec3 seen=vec3(0.);float a=r*r,nv=max(dot(n,v),.02);
 for(int i=0;i<4;i++){
  vec3 m=middle[i];if(i==0)m.xy+=key;
  float open=i==1?mix(1.,free,.7):openAt(place+n*.012,m,i==0?.34:.26);
  float all=reaches(place,n,m,right[i],up[i]);
  // Clay lets a little light through at its edges.
  float round_=isTable>.5?0.:.09*max(0.,dot(normalize(m-place),n)*.5+.5);
  vec3 lit=glow[i]*all/PI;
  // The point of the lamp that shines back the most.
  vec3 w=reflect(-v,n),b=normalize(cross(right[i],up[i]));float t=abs(dot(m-place,b))/max(abs(dot(w,b)),.001);
  vec3 hit=place+w*t-m;
  vec3 near_=m+right[i]*clamp(dot(hit,right[i])/dot(right[i],right[i]),-1.,1.)+up[i]*clamp(dot(hit,up[i])/dot(up[i],up[i]),-1.,1.);
  vec3 l=normalize(near_-place);float area=4.*length(right[i])*length(up[i]);float d=length(near_-place);
  vec3 h=normalize(l+v);float nl=max(dot(n,l),0.),f=.04+.96*pow(1.-max(dot(h,v),0.),5.);
  float wide=min(1.,a+sqrt(area)/(3.*d));float k=(r+1.)*(r+1.)/8.;
  float shine=ggx(wide,max(dot(n,h),0.))*f*nl/(4.*(nl*(1.-k)+k)*(nv*(1.-k)+k)+.001);
  float solidAngle=min(area*abs(dot(b,normalize(place-m)))/(d*d),2.);
  seen+=open*(colour*lit+glow[i]*shine*solidAngle);
  if(i<1)seen+=colour*glow[i]*round_*all/PI*vec3(1.,.72,.5)*open;
 }
 seen+=colour*vec3(.05,.055,.07)*.6*free;
 if(isTable>.5)seen*=mix(.35,1.,free);
 return seen*room*1.12;}`;

/** The word once it is made. */
export const CLAY = `${COMMON}
uniform sampler2D sky;
float openAt(vec3 p,vec3 m,float wide){return freeOf(p,m,wide);}
float skyAt(vec3 p,vec3 n){return texture(sky,flat_(p.xy)).r;}
vec2 marksAt(vec3 p){return flat_(p.xy);}
${CLAY_LOOK}
void main(){paint=vec4(clayAt(place,normalize(facing)),isTable>.5?0.:1.);}`;

/**
 * Glass, with paint inside it that never stands still. A look goes into the glass, bends, and walks on until it meets the
 * paint, once for each colour of light. What the skin of the glass throws back are the real lamps of the scene.
 */
export const GLASS = `${COMMON}
uniform sampler2D flowOne,flowTwo,streaks,waveOne,waveTwo;
uniform float isTable;uniform vec2 key;
uniform vec3 middle[7],right[7],up[7],glow[7];
vec4 flow(vec2 uv){return vec4(texture(flowOne,uv).rg,texture(flowTwo,uv).rg)*7.191-3.5956;}
vec3 stops(float t){t*=4.;
 vec3 c=mix(vec3(.004,.05,.9),vec3(.03,.16,1.),clamp(t,0.,1.));c=mix(c,vec3(.38,.04,.8),clamp(t-1.,0.,1.));
 c=mix(c,vec3(.95,.03,.22),clamp(t-2.,0.,1.));return mix(c,vec3(1.,.05,.012),clamp(t-3.,0.,1.));}
// Warm and cold paint in slow lumps that rise, pull apart and come together again, over the streaks of the brand film.
vec3 poured(vec2 p){
 float w=time*.16;
 vec4 slow=flow(flat_(p*.42+vec2(.12*sin(time*.07),-.3+.32*sin(time*.043))));
 vec2 bend=vec2(cos(time*.21)*slow.x+sin(time*.21)*slow.z,cos(time*.17)*slow.y+sin(time*.17)*slow.w);
 vec2 q=p+.05*bend+vec2(0.,.035*sin(time*.23+p.x*2.3));
 vec4 f=flow(flat_(q));
 float a=cos(w)*f.x+sin(w)*f.z,b=cos(w)*f.y+sin(w)*f.w;
 // A picture has few steps from dark to light, so four places are read and the steps melt together.
 vec2 u=flat_(q+.22*UNIT*vec2(a,b));vec2 o=vec2(.9/1536.,.9/634.);
 float s=(texture(streaks,u+o*vec2(1.,.4)).r+texture(streaks,u+o*vec2(-.4,1.)).r+texture(streaks,u+o*vec2(-1.,-.4)).r+texture(streaks,u+o*vec2(.4,-1.)).r)*2.0498-4.0997;
 float lump=sin(bend.x*1.5+p.x*2.1-time*.19)*cos(bend.y*1.4+p.y*5.-time*.27);
 float t=clamp(.5+p.x/3.5+.13*a+.1*s+.11*lump,0.,1.);t=t*t*(3.-2.*t);
 vec3 c=stops(t);
 float pale=.3*smoothstep(.95,1.,abs(sin(4.2*s+2.*a)));
 return c*clamp(.62+.42*s+.3*lump,.1,1.7)+pale*(.35+.8*c);}
vec3 lamps(vec3 p,vec3 w,float soft){vec3 sum=vec3(0.);
 for(int i=0;i<7;i++){vec3 m=middle[i];if(i==0)m.xy+=key;if(i>0&&i<4)m.x+=1.6*sin(time*.23)+key.x*1.5;
  vec3 b=normalize(cross(right[i],up[i]));float t=dot(m-p,b)/dot(w,b);if(t<=0.)continue;
  vec3 h=p+w*t-m;float x=abs(dot(h,right[i]))/dot(right[i],right[i]),y=abs(dot(h,up[i]))/dot(up[i],up[i]);
  float sx=soft*t/length(right[i])+.02,sy=soft*t/length(up[i])+.02;
  sum+=glow[i]*smoothstep(1.+sx,1.-sx,x)*smoothstep(1.+sy,1.-sy,y)/(1.+sx*.6);}
 return sum;}
// From a place in the glass along a look, to where the paint is. Below 0 there is none.
float walk(vec3 p,vec3 w){float t=.0;
 for(int i=0;i<9;i++){vec3 q=p+w*t;float d=max(edgeAt(q.xy)+.009,max(q.z-.08,.006-q.z));if(d<.0012)return t;t+=max(d*.9,.002);if(q.z<.0)return -1.;}return t;}
void main(){
 vec3 n=normalize(facing),v=normalize(cameraPosition-place);
 if(isTable>.5){
  float d=edgeAt(place.xy),out_=max(d,0.);
  // Neither the shade of the letters nor the shine of the paint comes this far.
  if(d>=.299){paint=vec4(0.);return;}
  float shade=1.-freeOf(vec3(place.xy,.001),middle[0],.5);
  // The paint shines on the table round it.
  vec2 e=vec2(.02,0.);vec2 in_=-normalize(vec2(edgeAt(place.xy+e.xy)-edgeAt(place.xy-e.xy),edgeAt(place.xy+e.yx)-edgeAt(place.xy-e.yx))+1e-5);
  vec3 c=stops(clamp(.5+place.x/3.6,0.,1.));
  vec3 spill=c*(.06*exp(-out_/.028)+.018*exp(-out_/.11))*smoothstep(.3,.2,out_);
  float solid=.62*shade*smoothstep(.28,.04,out_);
  paint=vec4(spill,solid);return;}
 float top=smoothstep(.5,.95,n.z);
 // The skin is not quite flat, and swells a little.
 vec2 uv=flat_(place.xy);float r=time*.28;vec4 k=vec4(cos(r),sin(r),.5*cos(1.7*r+1.),.5*sin(1.7*r+1.));
 vec2 e=vec2(2.5/512.,0.),e2=vec2(0.,2.5/211.);
 #define W(o) dot(k,vec4(texture(waveOne,uv+o).rg,texture(waveTwo,uv+o).rg))
 vec2 lean=vec2(W(e)-W(-e),W(e2)-W(-e2))*9.*.0013*UNIT/(2.*2.5*4.6/512.);
 n=normalize(n-vec3(lean*2.2*top,0.));
 float nv=max(dot(n,v),.001);
 float back=.04+.96*pow(1.-nv,5.);
 vec3 c=vec3(0.);
 vec3 mid=refract(-v,n,1./1.5);float t=walk(place,mid);
 vec3 hit=place+mid*max(t,0.);
 float inside=t<0.?0.:1.;
 vec3 one=refract(-v,n,1./1.46),three_=refract(-v,n,1./1.55);
 vec2 split=(one.xy/max(-one.z,.2)-three_.xy/max(-three_.z,.2))*max(place.z-hit.z,0.)*1.6;
 vec3 seen=poured(hit.xy);
 float far=length(split);
 if(far>.0004)seen=vec3(poured(hit.xy+split).r,seen.g,poured(hit.xy-split).b);
 // The paint has a rounded edge of its own, and the light comes from above.
 float rim=smoothstep(.0,.035,-(edgeAt(hit.xy)+.009));
 float wall=hit.z<.077?1.:0.;
 seen*=mix(.5,1.,rim)*mix(1.,.34+.5*clamp(hit.z/.08,0.,1.),wall);
 seen*=1.12+.28*smoothstep(-.35,.35,place.y);
 c=mix(seen*.12,seen,inside);
 // Glass takes a little of the light on the way.
 c*=exp(-vec3(.9,.5,.35)*max(t,0.)*1.4);
 vec3 w=reflect(-v,n);float soft=.012+.02*(1.-top)+.7*length(fwidth(n));
 c=c*.92+lamps(place,w,soft)*back*1.5;
 // Light that comes round inside the edge of the glass and leaves toward us.
 float edge=pow(1.-nv,2.2);
 vec3 in_=refract(-v,n,1./1.5);vec3 round_=reflect(in_,vec3(normalize(n.xy+1e-5),0.));
 c+=(lamps(place,vec3(round_.xy,abs(round_.z)),.12)*.035+vec3(.5,.62,1.)*.02)*edge;
 // Bubbles: each a dark ring with a spark.
 for(int j=0;j<2;j++){float s=j==0?17.:31.;vec2 g=hit.xy*s+vec2(0.,-time*(j==0?.05:.09));vec2 id=floor(g);
  if(chance(id+float(j)*9.)>.86){vec2 o=vec2(chance(id+3.),chance(id+5.))*.6+.2;float b=length(g-id-o)/(.05+.09*chance(id+7.));
   c*=1.-.45*smoothstep(1.15,.95,b)*smoothstep(.55,.95,b)*top;c+=vec3(.9)*smoothstep(.28,.0,length((g-id-o)/(.05+.09*chance(id+7.))-vec2(-.35,.45)))*top*.8;}}
 paint=vec4(c,1.);}`;

/** The film of the two: light as a camera sees it, with the line of light between the clay and the glass. */
export const FILM = `precision highp float;
in vec2 at;out vec4 paint;
uniform sampler2D clay,glass;uniform float front,lit,high,here,past_;
${LINE}
vec3 agx(vec3 v){
 v=mat3(.842479062,.042328242,.042375655,.0784336,.878468636,.0784336,.079223745,.079166127,.879142974)*max(v,vec3(0.));
 v=clamp((log2(max(v,vec3(1e-10)))+12.47393)/16.5,0.,1.);vec3 a=v*v,b=a*a;
 v=15.5*b*a-40.14*b*v+31.96*b-6.868*a*v+.4298*a+.1191*v-.00232;
 // A little more contrast and colour, as in the brand film.
 v=pow(max(v,vec3(0.)),vec3(1.2));float l=dot(v,vec3(.2126,.7152,.0722));v=l+1.22*(v-l);
 return max(mat3(1.196879005,-.052896852,-.052971636,-.098020881,1.15190313,-.09804345,-.099029744,-.098961177,1.151073673)*v,vec3(0.));}
vec3 seen_(vec3 c){return pow(agx(c),vec3(2.2));}
vec4 bloom(sampler2D t,vec2 p){return textureLod(t,p,2.5)*.05+textureLod(t,p,3.5)*.045+textureLod(t,p,4.5)*.03;}
void main(){
 vec2 p=vec2(at.x,1.-at.y);
 vec4 a=vec4(0.),b=vec4(0.);
 if(past_<1.){a=texture(clay,p);a.rgb+=bloom(clay,p).rgb*.4;}
 if(past_>0.){b=texture(glass,p);b.rgb+=bloom(glass,p).rgb;}
 vec3 from=seen_(a.rgb),to=seen_(b.rgb);
 float gone=past_<=0.?0.:past_>=1.?1.:clamp(.5-beyond(at,front)/.012,0.,1.);
 vec3 c=past_>0.&&past_<1.?turned(from,to,at,front,lit,high):mix(from,to,gone);
 vec2 room=smoothstep(vec2(0.),vec2(.1,.32),at)*smoothstep(vec2(1.),vec2(.9,.68),at);
 float solid=mix(a.a,b.a,gone);
 c*=mix(room.x*room.y,1.,step(.99,solid));
 // What is thrown in from below comes out of the dark, and not over the edge of the canvas.
 float near_=smoothstep(1.,.86,at.y);c*=near_;solid*=near_;
 c=pow(max(c,vec3(0.)),vec3(1./2.2));
 c+=(fract(sin(dot(gl_FragCoord.xy,vec2(12.9898,78.233)))*43758.5453)-.5)/255.;
 solid=clamp(max(solid,max(c.r,max(c.g,c.b))),0.,1.);
 paint=vec4(clamp(c,vec3(0.),vec3(solid)),solid)*here;}`;
