export const VERTEX: string = `#version 300 es
void main(){gl_Position=vec4(vec2((gl_VertexID<<1)&2,gl_VertexID&2)*2.-1.,0.,1.);}`;

export const FILM: string = `#version 300 es
precision highp float;
uniform sampler2D film;uniform vec2 size;uniform float soft;out vec4 color;
void main(){
  vec2 at=vec2(gl_FragCoord.x,size.y-gl_FragCoord.y)/size;
  if(soft<=0.){color=vec4(texture(film,at).rgb,1.);return;}
  // A disc of points, each of them already a little soft, so no grid shows.
  vec3 sum=vec3(0.);
  for(int i=0;i<48;i++){
    float r=sqrt((float(i)+.5)/48.),a=float(i)*2.39996;
    sum+=textureLod(film,at+soft*r*vec2(cos(a),sin(a))/size,max(0.,log2(soft*.3))).rgb;
  }
  color=vec4(sum/48.,1.);
}`;

/** A canvas as large as the film, laid over it. Its colours are already multiplied by how much they cover. */
export const SHEET: string = `#version 300 es
precision highp float;
uniform sampler2D sheet;uniform vec2 size;out vec4 color;
void main(){color=texture(sheet,vec2(gl_FragCoord.x,size.y-gl_FragCoord.y)/size);}`;

/**
 * One piece of thick glass with a round edge. The slope of the edge bends the film as glass with an index of 1.5 does,
 * and mirrors what of the film lies outside it.
 *
 * A wave of colour starts at a point and runs through the glass. It bends the film as it passes, leaves its colour in the
 * rim, and red, green and blue travel at slightly different speeds, as light in glass does. The rim takes the colour
 * unevenly and gives most of it back, so it never becomes an outline.
 */
export const GLASS: string = `#version 300 es
precision highp float;
uniform sampler2D film,ink;
uniform vec2 size,sheet;
uniform vec4 place;
uniform float corner,seen,time;
uniform vec4 wave[2];
uniform vec3 tint[2];
out vec4 color;
const float BEVEL=20.,THICK=36.;
float hash(vec2 p){p=fract(p*vec2(.1031,.1030));p+=dot(p,p.yx+33.33);return fract((p.x+p.y)*p.x);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
 return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y);}
float away(vec2 q){q=abs(q)-place.zw+corner;return min(max(q.x,q.y),0.)+length(max(q,0.))-corner;}
// Each point turns the pattern by its own angle, so a wide blur has no steps and no copies of what is behind it.
vec3 look(vec2 p,float blur){vec3 sum=vec3(0.);float start=hash(gl_FragCoord.xy)*6.2832;
 for(int i=0;i<40;i++){float turn=start+float(i)*2.39996,far=sqrt((float(i)+.5)/40.)*blur;
  sum+=textureLod(film,(p+vec2(cos(turn),sin(turn))*far)/size,log2(max(1.,blur*.3))).rgb;}
 return sum/40.;}
// How far the front of a wave is past a point, for red, green and blue.
vec3 past(vec4 w,float far){float front=1500.*(1.-exp(-max(w.z,0.)*.95));return front*vec3(1.05,1.,.95)-far;}
void main(){
 vec2 p=vec2(gl_FragCoord.x,size.y-gl_FragCoord.y),q=p-place.xy;
 float d=away(q);
 float shade=.46*exp(-max(0.,away(q-vec2(0.,18.))+8.)/30.);
 float cover=clamp(.5-d,0.,1.);
 if(cover==0.){color=vec4(0.,0.,0.,shade*seen);return;}
 vec2 e=vec2(.75,0.);
 vec2 out_=normalize(vec2(away(q+e.xy)-away(q-e.xy),away(q+e.yx)-away(q-e.yx))+1e-6);
 float inward=clamp(-d/BEVEL,0.,1.),rim=1.-inward,r3=rim*rim*rim;
 float angle=atan(min(3.2,r3/pow(max(1.-r3*rim,.02),.75)));
 float bend=tan(angle-asin(sin(angle)/1.5))*THICK;
 vec2 ripple=vec2(0.);vec3 rimlight=vec3(0.),face=vec3(0.);
 // Light gathers in some places of the rim and not in others, and the places drift.
 float gather=noise(q*.0085+vec2(time*.22,-time*.17))*.65+noise(q*.027+vec2(-time*.5,time*.36))*.35;
 gather=smoothstep(.28,.78,gather);
 for(int i=0;i<2;i++){
  if(wave[i].w<=0.)continue;
  vec2 from=q-wave[i].xy;float far=length(from);
  vec3 x=past(wave[i],far);
  vec3 here=smoothstep(0.,190.,x);
  float old=smoothstep(.5,2.8,wave[i].z);
  float train=sin(x.g*.052)*exp(-max(x.g,0.)/150.)*here.g*(1.-old);
  ripple+=from/max(far,1.)*train*13.*wave[i].w;
  vec3 crest=here*exp(-max(x,0.)/210.)*(.66+.34*sin(x*.052));
  // The colour of a new wave takes the place of the one before it.
  rimlight=mix(rimlight,vec3(0.),here*wave[i].w);
  rimlight+=tint[i]*(crest*.75*(1.-old)+here*mix(.5,.32,old)*(.2+1.1*gather))*wave[i].w;
  face+=tint[i]*here*exp(-max(x,0.)/150.)*.05*(1.-old)*wave[i].w;
 }
 // The film gives the panel its light and nothing else: a shape that can be made out behind the words looks like a stain.
 float blur=170.;
 vec2 to=p+ripple*(1.+rim);
 vec3 glass=inward<.985
  ?vec3(look(to-out_*bend*.84,blur).r,look(to-out_*bend,blur).g,look(to-out_*bend*1.16,blur).b)
  :look(to,blur);
 // The edge is nearly as dark as the panel. If it let more light through, something bright beside the panel would stand in it as a smear.
 glass=glass*mix(.27,.19,smoothstep(0.,1.,inward))+vec3(.017,.019,.024);
 float mirror=pow(sin(angle),4.);
 glass=mix(glass,look(p+out_*80.,170.)*.5,mirror*.2);
 // A thin line of colour at the edge, and a wide faint one that fades into the panel. It ends nowhere that can be seen.
 float melt=exp(d/mix(16.,44.,gather));
 glass+=rimlight*(melt*.085+exp(-pow((d+1.4)/1.3,2.))*.17)*(.6+glass)+face;
 float lit=max(dot(out_,normalize(vec2(-.5,-.86))),0.);
 glass+=exp(-pow((d+1.)/.8,2.))*(.03+.16*lit*lit);
 vec4 words=texture(ink,(q+place.zw+ripple*.22)/sheet);
 glass=glass*(1.-words.a)+words.rgb;
 // A grain too fine to see, without which a slow change of so dark a colour shows as steps.
 glass+=(hash(gl_FragCoord.xy+17.)-.5)/255.;
 float all=cover+shade*(1.-cover);
 color=vec4(glass*cover,all)*seen;
}`;
