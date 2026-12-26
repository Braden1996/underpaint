import {
  AdditiveBlending,
  HalfFloatType,
  LinearMipmapLinearFilter,
  Mesh,
  PerspectiveCamera,
  PlaneGeometry,
  type Scene,
  ShaderMaterial,
  Vector2,
  Vector3,
  type WebGLRenderer,
  WebGLRenderTarget,
} from "three";

/** Water on the floor. It draws the stage once more from below the ground, and lays that over the floor with small waves. */
export class WetFloor {
  readonly mesh: Mesh;
  readonly #target = new WebGLRenderTarget(4, 4, {
    type: HalfFloatType,
    generateMipmaps: true,
    minFilter: LinearMipmapLinearFilter,
  });
  readonly #below = new PerspectiveCamera();
  readonly #uniforms;

  constructor(strength: number) {
    this.#uniforms = {
      seen: { value: this.#target.texture },
      size: { value: new Vector2(1, 1) },
      time: { value: 0 },
      strength: { value: strength },
    };
    const material = new ShaderMaterial({
      uniforms: this.#uniforms,
      transparent: true,
      depthWrite: false,
      premultipliedAlpha: true,
      blending: AdditiveBlending,
      vertexShader:
        "varying vec3 place;void main(){vec4 p=modelMatrix*vec4(position,1.);place=p.xyz;gl_Position=projectionMatrix*viewMatrix*p;}",
      fragmentShader: `varying vec3 place;uniform sampler2D seen;uniform vec2 size;uniform float time,strength;
void main(){vec3 way=cameraPosition-place;float far=length(way);float low=way.z/far;
float wave=sin(place.x*5.1+2.*sin(place.y*2.3)+time*.6)+sin(place.y*7.7+place.x*1.7-time*.8);
float fine=sin(place.x*23.+place.y*31.+time*1.3)*.4;
vec2 at=gl_FragCoord.xy/size;at.y=1.-at.y;at+=vec2(wave*.0016,(wave+fine)*.0052)/(.4+far*.12);
float wet=smoothstep(-.9,.9,sin(place.x*.9+1.3)*sin(place.y*1.1+.4)+.35*sin(place.x*3.1+place.y*2.3));
vec3 light=texture2D(seen,at,mix(3.4,1.1,wet)).rgb*.7+texture2D(seen,at,4.6).rgb*.3;
float much=strength*(.12+.88*pow(1.-low,2.2))*mix(.5,1.,wet)*smoothstep(15.,8.,far);
gl_FragColor=vec4(min(light,vec3(3.))*much,0.);}`,
    });
    this.mesh = new Mesh(new PlaneGeometry(60, 60), material);
    this.mesh.position.z = 0.002;
    this.mesh.renderOrder = 1;
  }

  /** In pixels of the picture that the floor is drawn into. */
  resize(width: number, height: number): void {
    this.#uniforms.size.value.set(width, height);
    this.#target.setSize(Math.max(2, Math.round(width / 2)), Math.max(2, Math.round(height / 2)));
  }

  /** Makes the programs for the view from below, which are not those of the stage itself. */
  async compile(renderer: WebGLRenderer, scene: Scene, camera: PerspectiveCamera): Promise<void> {
    renderer.setRenderTarget(this.#target);
    const isMade = renderer.compileAsync(scene, camera);
    renderer.setRenderTarget(null);
    await isMade;
  }

  /** Looks at the stage from below. Call it before the stage itself is drawn. */
  reflect(
    renderer: WebGLRenderer,
    scene: Scene,
    camera: PerspectiveCamera,
    hidden: readonly Mesh[],
    time: number,
  ): void {
    const below = this.#below;
    const ahead = camera.getWorldDirection(new Vector3());
    below.position.set(camera.position.x, camera.position.y, -camera.position.z);
    below.up.set(0, 0, 1);
    below.lookAt(below.position.x + ahead.x, below.position.y + ahead.y, below.position.z - ahead.z);
    below.updateMatrixWorld();
    // The picture from below is upside down, so where the lens is shifted up it has to be shifted down.
    below.projectionMatrix.copy(camera.projectionMatrix);
    const shift = below.projectionMatrix.elements[9] ?? 0;
    below.projectionMatrix.elements[9] = -shift;
    below.projectionMatrixInverse.copy(below.projectionMatrix).invert();
    this.#uniforms.time.value = time;
    const away = [this.mesh, ...hidden];
    for (const mesh of away) {
      mesh.visible = false;
    }
    renderer.setRenderTarget(this.#target);
    renderer.render(scene, below);
    renderer.setRenderTarget(null);
    for (const mesh of away) {
      mesh.visible = true;
    }
  }
}
