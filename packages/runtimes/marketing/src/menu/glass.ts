import { Pane } from "../lib/pane.ts";
import type { Drop, Rect } from "./shape.ts";

/**
 * Glass with a round edge, in the shape of the bar and the sheet that hangs from it. Where the surface slopes, light is bent as glass with an index of 1.5 bends it, blue more than
 * red. The flat middle is frosted, so that words on it can be read. Its rim is blue at the left and red at the right, like
 * the glass of the opening.
 */
const FRAGMENT = `uniform sampler2D page;
uniform vec2 size,form;
uniform float ratio,bright;
uniform vec4 bar,sheet;
const float BEVEL=26.;
const float THICK=34.;
float box(vec2 p,vec2 middle,vec2 half_,float round_){vec2 q=abs(p-middle)-half_+round_;return min(max(q.x,q.y),0.)+length(max(q,0.))-round_;}
// The corner between the two is filled with a quarter of a circle. At the other side they share an edge, which stays straight.
float away(vec2 p){float a=box(p,bar.xy,bar.zw,bar.w),b=box(p,sheet.xy,sheet.zw,form.x);
 float left=sheet.x-sheet.z;float round_=form.y*smoothstep(left+form.y*2.,left+form.y,p.x)*smoothstep(bar.y,bar.y+bar.w*.5,p.y);
 if(round_<.01)return min(a,b);
 return max(round_,min(a,b))-length(max(vec2(round_-a,round_-b),0.));}
vec3 look(vec2 p,float blur){
 // Eleven places on a spiral, each already soft, make a blur without steps.
 vec3 sum=vec3(0.);
 for(int i=0;i<11;i++){float turn=float(i)*2.39996;float far=sqrt((float(i)+.5)/11.)*blur;
  sum+=textureLod(page,(p+vec2(cos(turn),sin(turn))*far)/size,log2(max(1.,blur*ratio*.42))).rgb;}
 return sum/11.;}
void main(){
 vec2 p=at*size;
 float d=away(p);
 float cover=clamp(.5-d*ratio,0.,1.);
 float shade=.5*exp(-max(0.,away(p-vec2(0.,12.))+4.)/13.)*smoothstep(0.,24.,min(min(p.x,p.y),min(size.x-p.x,size.y-p.y)));
 if(cover==0.){paint=vec4(0.,0.,0.,shade*bright);return;}
 vec2 e=vec2(.75,0.);
 vec2 slope=vec2(away(p+e.xy)-away(p-e.xy),away(p+e.yx)-away(p-e.yx));
 vec2 out_=slope/max(length(slope),.001);
 float inward=clamp(-d/BEVEL,0.,1.);
 float rim=1.-inward;
 float steep=min(3.2,rim*rim*rim/pow(max(1.-rim*rim*rim*rim,.02),.75));
 float angle=atan(steep);
 float bend=tan(angle-asin(sin(angle)/1.5))*THICK;
 // Where light is bent much, points that are next to each other come from far apart, and need a blur of their own.
 float blur=mix(1.5,16.,smoothstep(.1,.9,inward))+4.*rim*rim*rim;
 vec3 seen=inward<.98?vec3(look(p-out_*bend*.88,blur).r,look(p-out_*bend,blur).g,look(p-out_*bend*1.12,blur).b):look(p,blur);
 float grey=dot(seen,vec3(.3,.59,.11));
 seen=max(vec3(0.),mix(vec3(grey),seen,1.45));
 vec3 glass=mix(seen*1.12+.015,vec3(.075,.08,.092),mix(.12,.66,smoothstep(0.,.8,inward)));
 vec3 tint=mix(vec3(.18,.36,1.),vec3(1.,.24,.16),smoothstep(.2,.8,.5+.3*out_.x+.5*(p.x-bar.x)/max(bar.z*2.,1.)));
 // The light stands at the upper left. It also comes out of the glass on the other side, weaker.
 float lit=dot(out_,normalize(vec2(-.55,-.83)));
 float shine=lit>0.?pow(lit,1.6):.55*pow(-lit,2.4);
 float line=exp(-pow((d+1.)/.85,2.));
 glass+=line*(.08+.6*shine)+line*tint*.5;
 glass+=pow(rim,3.)*(shine*.14+tint*.17);
 glass*=1.-.22*pow(rim,2.)*max(0.,-lit);
 paint=vec4(glass*cover,cover+shade*(1.-cover))*bright;
}`;

export interface MenuGlass {
  /** Takes the page behind the glass. The canvas of the glass covers the same part of the window. */
  readonly over: (picture: HTMLCanvasElement, width: number, height: number, ratio: number) => void;
  /** Draws the glass. Places are counted from the corner of its canvas. `bright` fades all of it. */
  readonly draw: (drop: Drop, bright: number) => void;
}

const middle = ({ left, top, width, height }: Rect): readonly [number, number, number, number] => [
  left + width / 2,
  top + height / 2,
  width / 2,
  height / 2,
];

/** Glass on a canvas, or nothing where the browser has no WebGL 2. */
export function createGlass(canvas: HTMLCanvasElement): MenuGlass | undefined {
  const pane = Pane.open(canvas, FRAGMENT, true);
  if (pane === undefined) {
    return undefined;
  }
  return {
    over: (picture, width, height, ratio) => {
      [canvas.width, canvas.height] = [picture.width, picture.height];
      pane.set("size", width, height);
      pane.set("ratio", ratio);
      pane.picture("page", picture, true);
    },
    draw: ({ bar, sheet, join }, bright) => {
      pane.set("bar", ...middle(bar));
      pane.set("sheet", ...middle(sheet));
      pane.set("form", sheet.round, join);
      pane.set("bright", bright);
      pane.draw();
    },
  };
}
