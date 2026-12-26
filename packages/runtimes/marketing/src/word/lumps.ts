import { PIECES } from "./pieces.ts";
import { CLAY_LOOK, COMMON } from "./shaders.ts";

const COUNT = PIECES.length;

/** A box round each lump. Its sides are only where a look into it begins. */
export const LUMP_PLACE = `in vec3 position;
uniform mat4 projectionMatrix,viewMatrix;
uniform vec4 balls[${COUNT}],forms[${COUNT}];uniform vec4 letters[${COUNT}];
out vec3 place;out vec3 facing;flat out int own;
void main(){vec4 b=balls[gl_InstanceID],l=letters[gl_InstanceID];float r=b.w*1.4;
 vec3 low=vec3(min(b.xy-r,l.xy-l.zw-.03),max(0.,b.z-r)),top=vec3(max(b.xy+r,l.xy+l.zw+.03),max(b.z+r,.17));
 if(forms[gl_InstanceID].w<1.){low.xy=b.xy-r;top.xy=b.xy+r;}
 place=mix(low,top,position+.5);facing=vec3(0.,0.,1.);own=gl_InstanceID;
 gl_Position=b.w>0.?projectionMatrix*viewMatrix*vec4(place,1.):vec4(2.,2.,2.,1.);}`;

/** What stands in the way of the light while the letters are made: balls, and as much of every letter as there is. */
const BETWEEN = `
uniform sampler2D sky;
uniform vec4 balls[${COUNT}],forms[${COUNT}],letters[${COUNT}];
// The letters on either side of a place count for as much as they are near.
float formedAt(float x){float all=0.,e=0.;
 for(int i=0;i<${COUNT};i++){float near_=exp(-34.*max(abs(x-letters[i].x)-letters[i].z,0.));all+=near_;e+=near_*forms[i].x;}return e/max(all,1e-6);}
// How much of a letter is there where this dot is. It is the same for every lamp, so it is asked once.
float formed;
float openBut(vec3 p,vec3 m,float wide,int but){
 vec3 to=normalize(m-p);float open=1.;
 for(int i=0;i<${COUNT};i++){float r=balls[i].w*(1.-forms[i].x*forms[i].x);if(i==but||r<.01)continue;
  vec3 c=balls[i].xyz-p;float t=max(dot(c,to),0.);
  float d=length(c-to*t)-r;open*=smoothstep(-.5,.5,d/(wide*t+.01));}
 float much=smoothstep(.3,1.,formed);
 return much>0.?open*mix(1.,freeOf(p,m,wide),much):open;}
float skyBut(vec3 p,vec3 n,int but){float free=mix(1.,texture(sky,flat_(p.xy)).r,smoothstep(.35,1.,formed));
 for(int i=0;i<${COUNT};i++){if(i==but)continue;float r=balls[i].w;vec3 c=balls[i].xyz-p;float d=max(length(c),r);
  free*=1.-(1.-forms[i].x)*clamp(dot(n,c)/d*r*r/(d*d),0.,1.)*.95;}
 return free;}`;

/** The table under the lumps. */
export const LUMP_TABLE = `${COMMON}${BETWEEN}
float openAt(vec3 p,vec3 m,float wide){return openBut(p,m,wide,-1);}
float skyAt(vec3 p,vec3 n){return skyBut(p,vec3(0.,0.,1.),-1);}
vec2 marksAt(vec3 p){return flat_(p.xy);}
${CLAY_LOOK}
void main(){formed=formedAt(place.x);paint=vec4(clayAt(place,vec3(0.,0.,1.)),0.);}`;

/**
 * A lump on its way to a letter. A ball and the letter are both known as the distance to their skin, so everything between
 * them is a mix of two numbers, and the clay flows without a seam even where a letter has a hole.
 */
export const LUMP = `${COMMON}${BETWEEN}
flat in int own;
uniform mat4 projectionMatrix,viewMatrix;uniform sampler2D pieces;uniform float fine;
float openAt(vec3 p,vec3 m,float wide){return openBut(p,m,wide,own);}
float skyAt(vec3 p,vec3 n){vec3 at=vec3(p.xy,max(p.z,0.));
 float free=skyBut(at,n,own);return free*mix(mix(.4,1.,smoothstep(-.9,.5,n.z))*smoothstep(-.12,.1,p.z),1.,forms[own].x);}
// Every time a hand comes back it leaves other marks, until the last ones stay.
vec2 marksAt(vec3 p){float turn=floor(min(forms[own].x,.999)*7.);float last=step(6.,turn);
 vec2 move=(vec2(chance(vec2(turn,float(own))),chance(vec2(float(own),turn+3.)))-.5)*vec2(.05,.09)*(1.-last);
 vec2 thrown=forms[own].w<1.?balls[own].xy-letters[own].xy:vec2(0.);
 return flat_(p.xy-thrown)+move;}
${CLAY_LOOK}
float letterAt(vec2 p){vec2 q=(p-letters[own].xy)/1.1;q=clamp(vec2(q.x+.5,.5-q.y),.004,.996);
 vec2 cell=vec2(float(own%5),float(own/5));vec2 at=(cell+q)/vec2(5.,2.);float e=textureLod(pieces,vec2(at.x,1.-at.y),0.).r*2.-1.;return sign(e)*e*e*.3;}
float skin(vec3 p){
 vec4 b=balls[own],f=forms[own];vec3 u=p-b.xyz;float low_=1.-f.y;
 u=vec3(u.xy*sqrt(low_),u.z/low_);
 float c=cos(f.z),s=sin(f.z);vec3 w=vec3(u.x,c*u.y-s*u.z,s*u.y+c*u.z);w/=b.w;
 // No two lumps are the same, and none is a ball.
 float k=float(own)*2.4;float bumps=0.06*sin(w.x*2.+k)*sin(w.y*2.1+k*1.7+1.)+.05*sin(w.z*3.1+k*.6)*sin(w.x*2.9-k)+.012*sin(w.y*5.3+k)*sin(w.z*5.7+w.x*4.);
 float ball=(length(u)-b.w*(1.+bumps))*min(low_,.9);
 float e=f.x;if(e<=0.)return ball;
 const float ROUND=.03;
 vec2 q=vec2(letterAt(p.xy),abs(p.z-HIGH*.5)-HIGH*.5)+ROUND;
 float letter=min(max(q.x,q.y),0.)+length(max(q,0.))-ROUND;
 // Under the hand it is never quite even.
 float hand=.008*sin(3.1416*e)*sin(p.x*17.+k+e*7.)*sin(p.y*15.-k+e*5.);
 return mix(ball,letter,e)-hand;}
void main(){
 vec3 look=normalize(place-cameraPosition);float far=length(place-cameraPosition),t=0.,near_=1.,best=0.;
 float dot_=far*fine;bool isHit=false;
 for(int i=0;i<72;i++){vec3 p=place+look*t;float d=skin(p);
  if(d<near_){near_=d;best=t;}
  if(d<dot_*.4){isHit=true;best=t;break;}
  t+=max(d*.8,dot_*.35);if(p.z<-.01||t>1.4)break;}
 // A look that only just misses is a part of the edge.
 float cover=isHit?1.:clamp(1.-near_/dot_,0.,1.);
 if(cover<=.02)discard;
 vec3 p=place+look*best;const vec2 e=vec2(1.,-1.);float o=.0022;
 vec3 n=normalize(e.xyy*skin(p+e.xyy*o)+e.yyx*skin(p+e.yyx*o)+e.yxy*skin(p+e.yxy*o)+e.xxx*skin(p+e.xxx*o));
 vec4 at=projectionMatrix*viewMatrix*vec4(p,1.);gl_FragDepth=at.z/at.w*.5+.5;
 formed=formedAt(p.x);paint=vec4(clayAt(p,n),cover);}`;
