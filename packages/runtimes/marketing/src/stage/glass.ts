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

const VERTEX = "varying vec2 at;void main(){at=uv;gl_Position=vec4(position.xy,0.,1.);}";

/** The stage, with a pane of thick glass over it. In the glass stands the finished film, in the same frame as the stage. */
const FRAGMENT = `varying vec2 at;
uniform sampler2D stage,film,next;
uniform float turn,corner,shown,grown,time;
uniform vec2 size,middle,half_;
uniform vec4 frame;
float pane(vec2 p){vec2 q=abs(p)-half_+corner;return length(max(q,0.))+min(max(q.x,q.y),0.)-corner;}
float noise(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}
vec3 finished(vec2 p){vec2 u=clamp((p-frame.xy)/frame.zw,vec2(.001),vec2(.999));u.y=1.-u.y;
 float wipe=smoothstep(0.,.25,turn*1.25-(u.x*.7+(1.-u.y)*.3));
 return mix(texture2D(film,u).rgb,texture2D(next,u).rgb,wipe);}
void main(){
 vec2 p=vec2(at.x,1.-at.y)*size;
 vec3 colour=texture2D(stage,at).rgb;
 vec3 dark=vec3(.0044,.0048,.0056);
 colour=mix(colour,dark,grown*mix(.985,1.,smoothstep(frame.y+frame.w*.1,frame.y-60.,p.y)));
 vec2 q=p-middle;
 float d=pane(q);
 vec2 out_=normalize(vec2(pane(q+vec2(1.,0.))-pane(q-vec2(1.,0.)),pane(q+vec2(0.,1.))-pane(q-vec2(0.,1.)))+1e-5);
 colour*=1.-shown*(1.-grown)*.5*exp(-max(pane(q-vec2(0.,22.)),0.)/46.)*step(0.,d);
 if(d<1.){
  float rim=min(44.,min(half_.x,half_.y)*.24);
  float bend=pow(clamp(1.+d/rim,0.,1.),2.2)*(1.-grown);
  vec2 push=-out_*bend*rim*1.15;
  vec3 seen=vec3(finished(p+push*1.06).r,finished(p+push).g,finished(p+push*.94).b);
  vec3 behind=texture2D(stage,vec2((p.x+push.x)/size.x,1.-(p.y+push.y)/size.y)).rgb;
  seen=mix(seen,behind*1.4,bend*.3);
  float lit=dot(out_,normalize(vec2(-.55,-.83)));
  float edge=smoothstep(-2.6,-1.,d)*(1.-grown);
  seen+=edge*(.18+.75*pow(max(lit,0.),2.)+.42*pow(max(-lit,0.),3.))+bend*.1*max(lit,0.);
  colour=mix(colour,seen,shown*smoothstep(.8,-.8,d));
 }
 colour+=(noise(p+fract(time)*91.)-.5)*.005;
 gl_FragColor=vec4(colour,1.);
 #include <colorspace_fragment>
}`;

export interface Pane {
  readonly x: number;
  readonly y: number;
  /** Half of how wide and how high it is, in pixels. */
  readonly wide: number;
  readonly high: number;
  readonly corner: number;
  readonly shown: number;
  /** From a pane at 0 to the whole picture at 1. */
  readonly grown: number;
}

export class Glass {
  readonly #scene = new Scene();
  readonly #eye = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
  readonly #uniforms: Record<string, IUniform>;
  readonly #size = new Vector2();
  readonly #middle = new Vector2();
  readonly #half = new Vector2(1, 1);
  readonly #frame = new Vector4();

  constructor(stage: Texture, film: Texture) {
    this.#uniforms = {
      stage: { value: stage },
      film: { value: film },
      next: { value: film },
      turn: { value: 0 },
      corner: { value: 34 },
      shown: { value: 0 },
      grown: { value: 0 },
      time: { value: 0 },
      size: { value: this.#size },
      middle: { value: this.#middle },
      half_: { value: this.#half },
      frame: { value: this.#frame },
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

  draw(renderer: WebGLRenderer, pane: Pane, time: number): void {
    this.#middle.set(pane.x, pane.y);
    this.#half.set(pane.wide, pane.high);
    this.#set({ corner: pane.corner, shown: pane.shown, grown: pane.grown, time });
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
