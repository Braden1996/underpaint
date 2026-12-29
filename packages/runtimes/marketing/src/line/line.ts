import wave from "../assets/line/wave.png?url";
import { loadPicture } from "../lib/pane.ts";

/**
 * The line of light behind which one picture turns into another. It is the one of the brand film, where clay turns to
 * glass: the same wobble (`wave.png` holds it), the same width, the same blue to red, and the same grains that fly off.
 *
 * `beyond` says how far a place is from the line, as a share of the width: below 0 the line has passed it. A program that
 * uses it needs the picture `wave` and the number `time`.
 */
export const LINE = `uniform sampler2D wave;
uniform float time;
const vec3 COLD=vec3(.16,.36,1.),HOT=vec3(1.,.22,.12);
vec3 tintAt(float x){return mix(COLD,HOT,clamp(x*1.3-.15,0.,1.));}
float beyond(vec2 p,float front){
 float wobble=(texture(wave,p).r-.5)*8.+.16*sin(p.y*9.+time*1.7)+.1*sin(p.y*23.-time*2.6);
 return p.x+.1*(p.y-.5)+.022*wobble-front;}
float chance(float n){return fract(sin(n*91.345)*47453.5453);}
vec3 grains(vec2 p,float front,float high){vec3 sum=vec3(0.);
 for(int i=0;i<26;i++){float n=float(i)+1.;
  float lasts=.25+.5*chance(n*1.7);float round_=time/lasts+chance(n*3.1);float turn=floor(round_);
  float age=fract(round_)*lasts;float s=n+turn*31.;
  vec2 place=vec2(front+(chance(s)-.5)*.05+(.02+.1*chance(s*1.3))*age*2.,.1+.8*chance(s*2.1)-(.05+.16*chance(s*2.9))*age*2.+.12*age*age);
  vec2 away=(p-place)*vec2(1.,high);float size=.0006+.0011*chance(s*4.3);
  float fade=pow(1.-age/lasts,1.5);
  sum+=(tintAt(place.x)*.6+.5)*fade*1.6*(smoothstep(size*1.6,size*.6,length(away))+.12*exp(-dot(away,away)/(size*size*26.)));}
 return sum;}
// from with the line over it and to behind it. high is the height of the picture as a share of its width.
vec3 turned(vec3 from,vec3 to,vec2 p,float front,float lit,float high){
 float d=beyond(p,front);vec3 tint=tintAt(p.x);
 float past=clamp(.5-d/.012,0.,1.);
 float edge=exp(-pow(d/.007,2.))*lit;float warm=exp(-abs(d)/.05)*lit;
 float body=clamp(dot(from,vec3(.3333))*2.6-.35,0.,.7);
 vec3 hot=from+tint*warm*body*1.7;
 vec3 seen=mix(hot,to*(1.+1.6*warm)+tint*.1*warm,past);
 vec3 glow=(.55*tint+.6)*(.25+1.5*body)*.3*exp(-abs(d)/.014)+tint*warm*body*.4+tint*.16*exp(-abs(d)/.06);
 return seen+edge*(.25+1.5*body)*(.55*tint+.6)+glow*lit+grains(p,front,high)*lit;}
`;

let loaded: Promise<HTMLImageElement> | undefined;

/** The wobble of the line. Every program that draws the line shares one copy. */
export async function loadWave(): Promise<HTMLImageElement> {
  loaded ??= loadPicture(wave);
  return loaded;
}

/** Where the line stands when `share` of a picture has turned. At both ends it is outside, wobble and all. */
export const frontAt = (share: number): number => -0.16 + 1.32 * share;

/** How bright the line is: it goes out where nothing turns. */
export const litAt = (share: number): number => Math.min(1, share * 22, (1 - share) * 22);
