import {
  type IUniform,
  Mesh,
  OrthographicCamera,
  PlaneGeometry,
  Scene,
  ShaderMaterial,
  type Texture,
  Vector2,
  Vector4,
  type WebGLRenderer,
} from "three";

/** The most pieces of glass there can be. */
export const PIECES = 6;

const VERTEX = "varying vec2 at;void main(){at=uv;gl_Position=vec4(position.xy,0.,1.);}";

/**
 * The stage, with pieces of thick glass over it. In the glass stands the finished film, in the same frame as the stage.
 * A piece is a box with round corners, or a round shape with soft points. Its edge flows a little all the time, and more
 * after a hit. Its rim is blue on one side and red on the other. Left of the wipe the stage is detailed, and right of it are the blobs.
 */
const FRAGMENT = `varying vec2 at;
uniform sampler2D blobs,detailed,film,next;
uniform float turn,shown,grown,time,wipe,merge,dim;
uniform vec2 size;
uniform vec4 frame,near_;
uniform vec4 place[${PIECES}];
uniform vec4 form[${PIECES}];
uniform vec4 give[${PIECES}];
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
vec3 finished(vec2 p){vec2 u=clamp((p-near_.xy)/near_.zw,vec2(.001),vec2(.999));u.y=1.-u.y;
 float over=smoothstep(0.,.25,turn*1.25-(u.x*.7+(1.-u.y)*.3));
 return mix(texture2D(film,u).rgb,texture2D(next,u).rgb,over);}
vec3 stage(vec2 q){vec2 p=frame.xy+(q-near_.xy)*frame.zw/near_.zw;float moves=step(1.,wipe)*step(wipe,size.x-1.);
 float d=p.x-wipe-(sin(p.y*.012+time*1.4)*7.+sin(p.y*.031-time*2.1)*3.)*moves;
 moves*=smoothstep(frame.y-10.,frame.y+70.,p.y)*(1.-grown);
 float lens=exp(-d*d/500.)*moves;
 vec2 u=vec2((p.x-d*lens*.7)/size.x,1.-p.y/size.y);
 vec3 colour=d<0.?texture2D(detailed,u).rgb:texture2D(blobs,u).rgb;
 return colour+lens*lens*vec3(.16,.13,.12)+vec3(.9,.8,.76)*smoothstep(1.6,.2,abs(d))*moves;}
void main(){
 vec2 p=vec2(at.x,1.-at.y)*size;
 vec3 colour=stage(p);
 vec3 dark=vec3(.0044,.0048,.0056);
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
  vec3 seen=vec3(finished(p+push*1.12).r,finished(p+push).g,finished(p+push*.88).b);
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
 gl_FragColor=vec4(colour,1.);
 #include <colorspace_fragment>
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
  /** Where the detailed stage ends, in pixels from the left. */
  readonly wipe: number;
  readonly time: number;
}

export class Glass {
  readonly #scene = new Scene();
  readonly #eye = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
  readonly #uniforms: Record<string, IUniform>;
  readonly #size = new Vector2();
  readonly #frame = new Vector4();
  readonly #near = new Vector4();
  readonly #place = Array.from({ length: PIECES }, () => new Vector4());
  readonly #form = Array.from({ length: PIECES }, () => new Vector4());
  readonly #give = Array.from({ length: PIECES }, () => new Vector4());

  constructor(blobs: Texture, detailed: Texture, film: Texture) {
    this.#uniforms = {
      blobs: { value: blobs },
      detailed: { value: detailed },
      film: { value: film },
      next: { value: film },
      turn: { value: 0 },
      shown: { value: 0 },
      grown: { value: 0 },
      time: { value: 0 },
      wipe: { value: 0 },
      merge: { value: 0 },
      dim: { value: 0 },
      size: { value: this.#size },
      frame: { value: this.#frame },
      near_: { value: this.#near },
      place: { value: this.#place },
      form: { value: this.#form },
      give: { value: this.#give },
    };
    const material = new ShaderMaterial({
      uniforms: this.#uniforms,
      depthTest: false,
      vertexShader: VERTEX,
      fragmentShader: FRAGMENT,
    });
    const sheet = new Mesh(new PlaneGeometry(2, 2), material);
    sheet.frustumCulled = false;
    this.#scene.add(sheet);
  }

  /** The canvas, and where the frame of the film lies in it, in pixels of the page. */
  resize(width: number, height: number, frame: readonly [number, number, number, number]): void {
    this.#size.set(width, height);
    this.#frame.set(...frame);
  }

  /** From one film to the next, with `turn` from 0 to 1. */
  films(film: Texture, next: Texture, turn: number): void {
    this.#set({ film, next, turn });
  }

  draw(renderer: WebGLRenderer, pieces: readonly Piece[], { shown, grown, dim, near, wipe, time }: Moment): void {
    this.#near.set(...near);
    for (const [index, place] of this.#place.entries()) {
      const piece = pieces[index];
      if (piece === undefined) {
        place.w = 0;
        continue;
      }
      const { x, y, size, turn, half, corner, points, out, squash, shake } = piece;
      place.set(x, y, turn, size);
      this.#form[index]?.set(half[0], half[1], points > 0 ? out : corner, points);
      this.#give[index]?.set(squash[0], squash[1], shake, time * (1.1 + index * 0.17) + index * 2);
    }
    // Pieces run into each other like drops while one of them grows, and only touch before that.
    this.#set({ shown, grown, dim, wipe, time: time % 1000, merge: 6 + 60 * Math.min(1, grown * 4) });
    renderer.render(this.#scene, this.#eye);
  }

  #set(values: Readonly<Record<string, number | Texture>>): void {
    for (const [name, value] of Object.entries(values)) {
      const uniform = this.#uniforms[name];
      if (uniform !== undefined) {
        uniform.value = value;
      }
    }
  }
}
