import { LINE } from "../line/line.ts";
import type { Pane } from "../lib/pane.ts";

/** The most pieces of glass there can be. */
const PIECES = 6;

/**
 * One film in three looks, with pieces of thick glass over it. The stage shows one look, and in the glass stands another, in
 * the same frame. A piece is a box with round corners, or a round shape with soft points. Its edge flows a little all the
 * time, and more after a hit. Its rim is blue on one side and red on the other. `film` holds three pictures under each
 * other: the finished film, the blobs and the detailed one. Behind the line of light the stage is detailed, and before it are
 * the blobs. In the glass a second line goes from detailed to the finished film.
 */
export const GLASS: string = `uniform sampler2D film;
uniform float shown,grown,front,lit,merge,dim,inner,innerLit;
uniform vec2 size;
uniform vec4 frame,near_;
uniform vec4 place[${PIECES}];
uniform vec4 form[${PIECES}];
uniform vec4 give[${PIECES}];
${LINE}
const float ROWS=3.;
vec3 row(float which,vec2 u){u=clamp(u,vec2(.002,.004),vec2(.998,.996));return pow(texture(film,vec2(u.x,(which+u.y)/ROWS)).rgb,vec3(2.2));}
float noise(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}
vec2 pieces(vec2 p){float near=1e5;float big=100.;
 for(int i=0;i<${PIECES};i++){vec4 a=place[i];if(a.w<=0.)continue;vec4 f=form[i];vec4 g=give[i];
  vec2 q=p-a.xy;if(dot(q,q)>16.*a.w*a.w&&grown<=0.)continue;
  q=vec2((1.-g.x)*q.x-g.y*q.y,-g.y*q.x+(1.+g.x)*q.y)/(1.-g.x*g.x-g.y*g.y);
  float c=cos(a.z),s=sin(a.z);q=vec2(c*q.x+s*q.y,-s*q.x+c*q.y);
  float round_=atan(q.y,q.x+1e-4);
  float wave=a.w*(1.-grown)*((.007+.032*g.z)*sin(round_*3.+g.w)+(.005+.02*g.z)*sin(round_*5.-g.w*1.3+1.));
  float d;
  if(f.w>0.)d=(length(q)-a.w*(1.+f.z*cos(f.w*round_)))*.92;
  else{vec2 b=abs(q)-f.xy+f.z;d=length(max(b,0.))+min(max(b.x,b.y),0.)-f.z;}
  d-=wave;
  float mixed=max(merge-abs(near-d),0.)/max(merge,.001);
  if(d<near)big=a.w;
  near=min(near,d)-mixed*mixed*merge*.25;}
 return vec2(near,big);}
vec3 through(vec2 p){vec2 u=(p-near_.xy)/near_.zw;
 if(innerLit<=0.)return row(inner>.5?0.:2.,u);
 vec2 s=p/size;float d=beyond(s,inner);u.x-=d*exp(-d*d/.0009)*.5*innerLit;
 // The detailed film is bright already, so the line burns less here than on the stage.
 return turned(row(2.,u),row(0.,u),s,inner,innerLit*.45,size.y/size.x);}
// The guide as a set at night: a blue lamp at the left, a red one at the right, and it goes dark toward the words.
vec3 night(vec3 c,vec2 u){float most=max(c.r,max(c.g,c.b));float colour=smoothstep(.1,.5,(most-min(c.r,min(c.g,c.b)))/(most+.02));
 vec3 lamp=mix(vec3(.05,.09,.27),vec3(.29,.055,.05),smoothstep(.12,.9,u.x))+vec3(.05)*(1.-abs(u.x-.5)*1.4);
 return mix(c*lamp*1.5,c*.62,colour);}
vec3 stage(vec2 q){vec2 p=frame.xy+(q-near_.xy)*frame.zw/near_.zw;vec2 u=(p-frame.xy)/frame.zw;
 vec2 s=p/size;
 float d=beyond(s,front);
 vec2 bent=u;bent.x-=d*exp(-d*d/.0009)*.8*lit;
 vec3 blobs=night(row(1.,bent),u),detailed=night(row(2.,bent),u)*.8;
 vec3 c=lit>0.?turned(blobs,detailed,s,front,lit*(1.-grown),size.y/size.x):(front>.5?detailed:blobs);
 return mix(vec3(.0017,.00197,.0026),c,smoothstep(.02,.42,u.y)*smoothstep(1.02,.9,u.y*.92));}
void main(){
 vec2 p=at*size;
 vec3 colour=stage(p);
 vec3 dark=vec3(.0017,.00197,.0026);
 colour=mix(colour,dark,grown*.9);
 vec2 here=pieces(p);
 float d=here.x;
 float under=pieces(p-vec2(0.,here.y*.16)).x;
 colour*=1.-shown*(1.-grown)*.5*exp(-max(under,0.)/(here.y*.34))*step(0.,d);
 if(d<here.y*.5){
  vec2 out_=normalize(vec2(pieces(p+vec2(1.,0.)).x-pieces(p-vec2(1.,0.)).x,pieces(p+vec2(0.,1.)).x-pieces(p-vec2(0.,1.)).x)+1e-5);
  // The blue tubes light a piece from the left, and the red ones from the right.
  vec3 tint=mix(vec3(.03,.13,1.),vec3(1.,.045,.02),smoothstep(.22,.78,.32*p.x/size.x+.34+.34*out_.x));
  colour+=tint*exp(-max(d,0.)/(here.y*.1))*.085*shown*(1.-grown)*step(0.,d);
  float rim=clamp(here.y*.34,14.,54.);
  float depth=clamp(1.+d/rim,0.,1.);
  float bend=pow(depth,2.4)*(1.-grown);
  vec2 push=-out_*bend*rim*1.2;
  vec3 seen=vec3(through(p+push*1.12).r,through(p+push).g,through(p+push*.88).b);
  vec3 behind=stage(p+push*1.4);
  seen=mix(seen,behind*1.5+.02,bend*.42);
  float lit=dot(out_,normalize(vec2(-.55,-.83)));
  float edge=smoothstep(-2.8,-.9,d)*(1.-grown);
  float inner=smoothstep(.34,.2,abs(depth-.52))*(1.-grown);
  vec3 film_=.5+.5*cos(6.283*(vec3(0.,.33,.67)+depth*.9+lit*.35));
  seen+=edge*(.1+.5*pow(max(lit,0.),2.)+.25*pow(max(-lit,0.),3.));
  seen+=tint*(edge*.8+bend*.26);
  seen+=bend*(.1*max(lit,0.)+film_*.025)+inner*.028*max(lit,0.);
  colour=mix(colour,seen,shown*smoothstep(.8,-.8,d));
 }
 colour=mix(colour,dark,dim);
 colour+=(noise(p+fract(time)*91.)-.5)*.005;
 paint=vec4(pow(max(colour,vec3(0.)),vec3(1./2.2)),1.);
}`;

/** One piece of glass, in pixels of the page. */
export interface Piece {
  readonly x: number;
  readonly y: number;
  readonly size: number;
  readonly turn: number;
  /** Half of how wide and how high a box is, and how round its corners are. */
  readonly half: readonly [number, number];
  readonly corner: number;
  /** How many soft points a round piece has, and how far they stand out. A box has none. */
  readonly points: number;
  readonly out: number;
  readonly squash: readonly [number, number];
  readonly shake: number;
}

export interface Moment {
  readonly shown: number;
  /** From pieces at 0 to the whole picture at 1. */
  readonly grown: number;
  /** How far everything has gone into the dark of the page, from 0 to 1. */
  readonly dim: number;
  /** Where the frame of the film is now. It comes closer while a piece grows, and the stage comes with it. */
  readonly near: readonly [number, number, number, number];
  /** Where the line of light stands, and how bright it is. */
  readonly front: number;
  readonly lit: number;
  /** The same of the line in the glass, which turns the detailed film into the finished one. */
  readonly inner: number;
  readonly innerLit: number;
  readonly time: number;
}

/** Draws one moment of the glass on a pane that has the program `GLASS`. */
export function drawGlass(
  pane: Pane,
  pieces: readonly Piece[],
  { shown, grown, dim, near, front, lit, inner, innerLit, time }: Moment,
): void {
  const [place, form, give] = [0, 1, 2].map(() => new Float32Array(PIECES * 4));
  if (place === undefined || form === undefined || give === undefined) {
    return;
  }
  for (const [index, piece] of pieces.entries()) {
    const { x, y, size, turn, half, corner, points, out, squash, shake } = piece;
    place.set([x, y, turn, size], index * 4);
    form.set([half[0], half[1], points > 0 ? out : corner, points], index * 4);
    give.set([squash[0], squash[1], shake, time * (1.1 + index * 0.17) + index * 2], index * 4);
  }
  pane.list("place", place);
  pane.list("form", form);
  pane.list("give", give);
  pane.set("near_", ...near);
  pane.set("shown", shown);
  pane.set("grown", grown);
  pane.set("dim", dim);
  pane.set("front", front);
  pane.set("lit", lit);
  pane.set("inner", inner);
  pane.set("innerLit", innerLit);
  pane.set("time", time % 1000);
  // Pieces run into each other like drops while one of them grows, and only touch before that.
  pane.set("merge", 6 + 60 * Math.min(1, grown * 4));
  pane.draw();
}
