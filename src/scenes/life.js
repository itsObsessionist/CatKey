// Brings a still picture to life as a wallpaper: a slow camera drift, the lights in the
// picture breathing and flickering, rain falling over it (lit by those lights), a soft
// vignette and a subtle film grain. One WebGL2 shader over the picture; nothing else.

const VERT = `#version 300 es
in vec2 p;
out vec2 v;
void main() { v = p * 0.5 + 0.5; gl_Position = vec4(p, 0.0, 1.0); }`;

const FRAG = `#version 300 es
precision highp float;
in vec2 v;
out vec4 o;
uniform sampler2D tex;
uniform vec2 res;      // canvas, in pixels
uniform vec2 img;      // picture, in pixels
uniform float t;
uniform float rain;    // 0..1
uniform float grain;   // 0..1
uniform float drift;   // 0..1
uniform float glow;    // 0..1

float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

// One layer of falling streaks: cells of slanted lines moving down the screen.
float streaks(vec2 uv, float cols, float speed, float len, float seed, float density) {
  uv.x += uv.y * 0.16;
  vec2 p = vec2(uv.x * cols, uv.y * cols * 0.28 + t * speed);
  vec2 id = floor(p), f = fract(p);
  float h = hash(id + seed);
  if (h > density) return 0.0;
  float xc = 0.15 + 0.7 * hash(id + seed + 3.1);
  float w = 0.06;
  float line = smoothstep(w, 0.0, abs(f.x - xc));
  float d = f.y - hash(id + seed + 7.7) * 0.6;
  return line * smoothstep(0.0, 0.03, d) * smoothstep(len, 0.0, d);
}

void main() {
  // Cover the screen with the picture, then drift the view very slowly.
  vec2 uv = v;
  float sa = res.x / res.y, ia = img.x / img.y;
  vec2 scale = sa > ia ? vec2(1.0, ia / sa) : vec2(sa / ia, 1.0);
  float zoom = 1.0 + drift * (0.045 + 0.012 * sin(t * 0.031));
  vec2 pan = drift * 0.014 * vec2(sin(t * 0.047), cos(t * 0.036));
  vec2 st = (uv - 0.5) * scale / zoom + 0.5 + pan;
  st.y = 1.0 - st.y;

  vec3 col = texture(tex, st).rgb;

  // The picture's own lights: a cheap bloom from the blurred (mipmapped) picture, breathing
  // and flickering a little, each light at its own pace.
  vec3 soft = textureLod(tex, st, 5.0).rgb * 0.6 + textureLod(tex, st, 6.5).rgb * 0.55;
  vec3 bright = max(soft - 0.42, 0.0) * 1.7;
  float n = noise(st * 5.0 + vec2(0.0, t * 0.22));
  float flick = 0.72 + 0.42 * n + 0.06 * sin(t * 9.0 + n * 30.0) * step(0.78, n);
  col += bright * flick * 0.6 * glow;
  float lum = dot(col, vec3(0.299, 0.587, 0.114));
  col += col * smoothstep(0.62, 0.95, lum) * (flick - 0.9) * 0.35 * glow;

  // Rain: three depths, brighter where the picture is lit.
  if (rain > 0.0) {
    vec2 r = v * vec2(sa, 1.0);
    float s = streaks(r, 22.0, 1.35, 0.55, 1.0, 0.3) * 0.42
            + streaks(r + 0.37, 38.0, 1.9, 0.42, 9.0, 0.28) * 0.32
            + streaks(r + 0.71, 70.0, 2.6, 0.32, 17.0, 0.24) * 0.22;
    float lit = dot(soft, vec3(0.333));
    vec3 tint = mix(vec3(0.58, 0.68, 0.85), soft * 2.2 + 0.25, 0.55);
    col += s * tint * (0.1 + 0.85 * lit) * rain;
  }

  // A soft vignette, then grain that lives mostly in the mid-tones.
  float vig = smoothstep(1.15, 0.3, length((v - 0.5) * vec2(sa * 0.75, 1.0)));
  col *= mix(0.78, 1.0, vig);
  float g = hash(gl_FragCoord.xy * 0.73 + fract(t * 7.13) * vec2(91.7, 47.3)) - 0.5;
  float mid = 1.0 - abs(dot(col, vec3(0.333)) - 0.45) * 1.2;
  col += g * 0.06 * grain * clamp(mid, 0.35, 1.0);
  o = vec4(col, 1.0);
}`;

function compile(gl, type, src) {
  const s = gl.createShader(type);
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) || 'shader');
  return s;
}

/** Loads a picture (url) and starts it living on `canvas`. Resolves to { pause, resume, stop }. */
export async function start(canvas, { src, quality = 'auto', rain = true, grain = true, glow = true, drift = true } = {}) {
  const pic = new Image();
  pic.decoding = 'async';
  pic.src = src;
  await pic.decode();
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'low-power', preserveDrawingBuffer: false });
  if (!gl) throw new Error('no webgl2');
  const prog = gl.createProgram();
  gl.attachShader(prog, compile(gl, gl.VERTEX_SHADER, VERT));
  gl.attachShader(prog, compile(gl, gl.FRAGMENT_SHADER, FRAG));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog) || 'link');
  gl.useProgram(prog);
  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  const loc = gl.getAttribLocation(prog, 'p');
  gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, pic);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);

  const U = (n) => gl.getUniformLocation(prog, n);
  const u = { res: U('res'), img: U('img'), t: U('t'), rain: U('rain'), grain: U('grain'), drift: U('drift'), glow: U('glow') };
  gl.uniform1i(U('tex'), 0);
  gl.uniform2f(u.img, pic.naturalWidth, pic.naturalHeight);
  gl.uniform1f(u.rain, rain ? 1 : 0);
  gl.uniform1f(u.grain, grain ? 1 : 0);
  gl.uniform1f(u.drift, drift ? 1 : 0);
  gl.uniform1f(u.glow, glow ? 1 : 0);

  const ratio = quality === 'high' ? Math.min(devicePixelRatio, 1.5) : quality === 'low' ? 0.6 : Math.min(devicePixelRatio, 1);
  const size = () => {
    canvas.width = Math.round(innerWidth * ratio);
    canvas.height = Math.round(innerHeight * ratio);
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.uniform2f(u.res, canvas.width, canvas.height);
  };
  size();
  addEventListener('resize', size);

  // Drawn 30 times a second (24 on low): a timer waits out the gap between frames and the
  // drawing goes on the screen's next frame. Asking for every one of the screen's frames
  // (120 a second on a ProMotion Mac) and skipping three in four woke the page for nothing.
  let raf = 0, timer = 0, last = 0, time = Math.random() * 100, paused = false, stopped = false;
  const fps = quality === 'low' ? 24 : 30;
  const draw = (now) => {
    raf = 0;
    if (paused || stopped) return;
    time += Math.min(0.1, (now - (last || now)) / 1000);
    last = now;
    gl.uniform1f(u.t, time);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    timer = setTimeout(() => { timer = 0; if (!paused && !stopped) raf = requestAnimationFrame(draw); }, Math.max(4, 1000 / fps - 6));
  };
  const halt = () => { if (raf) cancelAnimationFrame(raf); if (timer) clearTimeout(timer); raf = 0; timer = 0; };
  raf = requestAnimationFrame(draw);
  return {
    pause() { paused = true; halt(); },
    resume() { if (stopped || !paused) return; paused = false; last = 0; halt(); raf = requestAnimationFrame(draw); },
    stop() { stopped = true; halt(); removeEventListener('resize', size); gl.deleteTexture(tex); gl.getExtension('WEBGL_lose_context')?.loseContext(); },
    frame(tm) { time = tm; gl.uniform1f(u.t, time); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); },
  };
}
