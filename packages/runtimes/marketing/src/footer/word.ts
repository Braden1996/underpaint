import clay from "../assets/word/clay.webp?url";
import glass from "../assets/word/glass.webp?url";
import relief from "../assets/word/relief.webp?url";
import { isStill } from "../lib/films.ts";
import { onScroll, through } from "../lib/motion.ts";
import { loadPicture, Pane } from "../lib/pane.ts";
import { clamp, smooth } from "../lib/share.ts";
import { frontAt, LINE, litAt, loadWave } from "../line/line.ts";

/**
 * The word in clay, and in glass behind the line of light, from the same scene as in the brand film. `relief` holds how its
 * skin leans to the right and down, and how far a place is from the edge of the letters: it lets a lamp run over the glass.
 */
const WORD = `uniform sampler2D relief,clay,glass;
uniform float front,lit,high,wide,here,tall;
uniform vec2 lamp;
${LINE}
vec3 light(sampler2D picture,vec2 p){return pow(texture(picture,p).rgb,vec3(2.2));}
float edgeAt(vec2 p){return (texture(relief,p).b-.5)*51.2;}
// The colour in the glass drifts a little, and bends toward the edges of a letter.
vec3 poured(vec2 p,vec3 n,float edge){
 float thin=1.-n.z,deep=smoothstep(1.,9.,edge);
 vec2 drift=vec2(sin(p.y*31.+time*.5+p.x*9.),cos(p.x*37.-time*.42+p.y*7.))*.0022*deep;
 vec2 bend=-n.xy*.006*thin*deep+drift;
 vec3 c=vec3(light(glass,at+bend*1.25).r,light(glass,at+bend).g,light(glass,at+bend*.75).b);
 c=c*(1.15-.55*smoothstep(.5,.95,thin));
 vec3 r=reflect(vec3(0.,0.,-1.),n);
 float bar=smoothstep(.12,0.,abs(r.y+.62+.12*(lamp.y-.5)))*smoothstep(1.,.2,abs(r.x-(lamp.x-p.x)*.8));
 float spot=pow(max(dot(r,normalize(vec3((lamp-p)*vec2(1.5,1.4),.55))),0.),90.);
 float rim=smoothstep(5.,.4,edge);
 c+=vec3(.95,.97,1.)*(bar*.4+spot*1.4);
 c+=mix(vec3(.25,.45,1.),vec3(1.,.35,.25),p.x)*(rim*.4+pow(thin,3.)*.35);
 return c+rim*pow(max(dot(n.xy,normalize(vec2(-.4,-.9))),0.),2.)*.5;}
void main(){
 // The canvas is higher than the word, so that the light of the line has room.
 vec2 p=vec2(at.x,(at.y-.5)*tall+.5);
 float edge=edgeAt(p);
 float soft=max(.7,1600./wide*.7);
 float cover=smoothstep(-soft,soft,edge);
 vec2 lean=(texture(relief,p).rg-.5)*2.;
 vec3 n=vec3(lean,sqrt(max(0.,1.-dot(lean,lean))));
 // The table under the clay is gone before the picture ends.
 vec2 room=smoothstep(vec2(0.),vec2(.2,.48),at)*smoothstep(vec2(1.),vec2(.8,.52),at);
 float table=room.x*room.y;
 vec3 spill=mix(vec3(.05,.13,.8),vec3(.85,.08,.05),p.x)*max(0.,exp(-max(-edge,0.)/6.)-.02)*.4;
 vec3 from=max(light(clay,at)*2.1-.004,0.)*mix(table*.55,1.,cover);
 vec3 to=mix(spill,poured(p,n,edge),cover);
 vec3 seen=lit>0.?turned(from,to,at,front,lit,high*tall):(front>.5?to:from);
 vec2 near_=smoothstep(vec2(0.),vec2(.1,.3),at)*smoothstep(vec2(1.),vec2(.9,.7),at);
 seen=mix(seen*near_.x*near_.y,seen,cover);
 seen=pow(max(seen,vec3(0.)),vec3(1./2.2));
 float past=smoothstep(.02,-.02,beyond(at,front));
 float shade=smoothstep(-18.,14.,edgeAt(p-vec2(.0045,.03)))*.6*past;
 float solid=clamp(max(max(cover,shade),max(seen.r,max(seen.g,seen.b))),0.,1.);
 paint=vec4(min(seen,vec3(solid)),solid)*here;
}`;

/** The relief is this many pixels wide and high. */
const SHAPE = [1600, 389] as const;
/** The canvas is this many times as high as that. `footer.astro` gives it the same shape. */
const TALLER = 2;

/** Draws the word at the end of the page. It comes in clay, and the line of light turns it into glass as somebody scrolls on. */
export async function openWord(section: HTMLElement, canvas: HTMLCanvasElement): Promise<void> {
  const pane = Pane.open(canvas, WORD, true);
  if (pane === undefined) {
    return;
  }
  const [shape, first, second, wave] = await Promise.all([
    loadPicture(relief),
    loadPicture(clay),
    loadPicture(glass),
    loadWave(),
  ]);
  pane.picture("relief", shape, true);
  pane.picture("clay", first, true);
  pane.picture("glass", second, true);
  pane.picture("wave", wave);
  pane.set("high", SHAPE[1] / SHAPE[0]);
  pane.set("tall", TALLER);
  let goal = 0;
  let now = 0;
  let last = 0;
  let next = 0;
  let isNear = false;
  const lamp: [number, number] = [0.36, -0.5];
  const aim: [number, number] = [...lamp];

  const draw = (time: number): void => {
    const passed = Math.min(0.05, (time - last) / 1000);
    last = time;
    // The line runs after the page, so that a short turn of the wheel does not tear it.
    now = isStill() ? goal : now + (goal - now) * Math.min(1, passed * 5);
    for (const side of [0, 1] as const) {
      lamp[side] += (aim[side] - lamp[side]) * Math.min(1, passed * 4);
    }
    const share = clamp((now - 0.3) / 0.45);
    pane.set("here", smooth(clamp(now / 0.16)));
    pane.set("front", frontAt(share));
    pane.set("lit", litAt(share));
    pane.set("lamp", ...lamp);
    pane.set("time", isStill() ? 1 : (time / 1000) % 1000);
    pane.draw();
    next = isNear && !isStill() ? requestAnimationFrame(draw) : 0;
  };
  const wake = (): void => {
    if (next === 0) {
      last = performance.now();
      next = requestAnimationFrame(draw);
    }
  };
  new ResizeObserver(() => {
    const dots = Math.min(2, devicePixelRatio);
    [canvas.width, canvas.height] = [Math.round(canvas.clientWidth * dots), Math.round(canvas.clientHeight * dots)];
    pane.set("wide", canvas.width);
    wake();
  }).observe(canvas);
  onScroll(section, () => {
    // A page without the long way down shows the glass at once.
    goal = section.offsetHeight > innerHeight * 1.2 ? through(section) : 1;
    section.style.setProperty("--through", String(smooth(clamp((goal - 0.5) / 0.35))));
    wake();
  });
  new IntersectionObserver(([entry]) => {
    isNear = entry?.isIntersecting ?? false;
    wake();
  }).observe(section);
  addEventListener("pointermove", ({ clientX, clientY, pointerType }) => {
    if (pointerType === "mouse") {
      const box = canvas.getBoundingClientRect();
      aim[0] = (clientX - box.left) / box.width;
      aim[1] = Math.min(-0.15, ((clientY - box.top) / box.height) * 0.4 - 0.5);
    }
  });
  section.dataset["ready"] = "";
}
