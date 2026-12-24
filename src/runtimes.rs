pub const STAGE_RUNTIME_JS: &str = r##"(() => {
  const STAGES = [
__STAGES__
  ];
  const PAINTS = ["#E11D48", "#38BDF8", "#10B981", "#CBD5E1", "#F59E0B", "#6366F1"];
  const GRADES = ["STUDIO", "CINEMATIC", "NEON", "NOIR"];
  const MODES = ["watch", "torus", "crystal", "sphere", "cube"];
  const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const hexToRgb = (hex) => {
    const h = String(hex || "#38BDF8").replace("#", "");
    const f = h.length === 3 ? h.split("").map((c) => c + c).join("") : h;
    const n = parseInt(f, 16) || 0x38bdf8;
    return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
  };
  const cross = (a, b) => [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
  const norm = (v) => { const l = Math.hypot(v[0],v[1],v[2]) || 1; return [v[0]/l,v[1]/l,v[2]/l]; };
  const pushTri = (pos, nrm, col, mat, a, b, c, color, m) => {
    const e1 = [b[0]-a[0],b[1]-a[1],b[2]-a[2]], e2 = [c[0]-a[0],c[1]-a[1],c[2]-a[2]];
    const n = norm(cross(e1, e2));
    for (const p of [a,b,c]) { pos.push(...p); nrm.push(...n); col.push(...color); mat.push(...m); }
  };
  const pushTriSmooth = (pos, nrm, col, mat, a, b, c, na, nb, nc, color, m, uv, uva, uvb, uvc) => {
    pos.push(...a,...b,...c); nrm.push(...na,...nb,...nc); col.push(...color,...color,...color); mat.push(...m,...m,...m);
    if (uv) uv.push(...(uva||[0,0]), ...(uvb||[0,0]), ...(uvc||[0,0]));
  };
  const pushBox = (pos,nrm,col,mat,cx,cy,cz,sx,sy,sz,color,m,rotZ=0) => {
    const hx=sx/2, hy=sy/2, hz=sz/2, cz0=Math.cos(rotZ), sz0=Math.sin(rotZ);
    const xf=(x,y,z)=>[x*cz0-y*sz0+cx, x*sz0+y*cz0+cy, z+cz];
    const V=[[-hx,-hy,hz],[hx,-hy,hz],[hx,hy,hz],[-hx,hy,hz],[-hx,-hy,-hz],[hx,-hy,-hz],[hx,hy,-hz],[-hx,hy,-hz]].map(v=>xf(...v));
    const F=[[0,1,2,3],[5,4,7,6],[4,0,3,7],[1,5,6,2],[3,2,6,7],[4,5,1,0]];
    for (const [a,b,c,d] of F) { pushTri(pos,nrm,col,mat,V[a],V[b],V[c],color,m); pushTri(pos,nrm,col,mat,V[a],V[c],V[d],color,m); }
  };
  const MAT_PRESETS = {
    carpaint: [0.88, 0.13, 0.0],
    chrome:   [0.98, 0.06, 0.0],
    glass:    [0.92, 0.04, 0.0],
    matte:    [0.05, 0.78, 0.0],
    carbon:   [0.32, 0.42, 0.0],
    emissive: [0.12, 0.08, 2.8],
    gold:     [0.96, 0.14, 0.0],
    copper:   [0.92, 0.22, 0.0],
    cream:      [0.04, 0.22, -1.0], // subsurface glossy marker (alias: subsurface)
    subsurface: [0.04, 0.22, -1.0],
    paper:    [0.08, 0.36, 0.0],  // coated semi-gloss label paper
    litho:    [0.10, 0.30, 0.0],  // offset lithographed tin label
  };
  // Chaikin corner-cutting subdivision for smooth curved silhouettes & lathe profiles
  function subdivideProfile(pts, iters = 2, closed = true) {
    let cur = pts.slice();
    for (let it = 0; it < iters; it++) {
      if (cur.length < 3) break;
      const next = [];
      if (!closed) next.push(cur[0]);
      const count = closed ? cur.length : cur.length - 1;
      for (let i = 0; i < count; i++) {
        const a = cur[i], b = cur[(i + 1) % cur.length];
        next.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25]);
        next.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]);
      }
      if (!closed) next.push(cur[cur.length - 1]);
      cur = next;
    }
    return cur;
  }
  // Smooth beveled solid box (chamfered rings across 3 steps — eliminates sharp Lego edges)
  function pushBeveledBox(pos,nrm,col,mat,cx,cy,cz,sx,sy,sz,bevel,color,m) {
    const b = Math.min(bevel, Math.min(sx, sy, sz) * 0.42);
    const ix = sx / 2 - b, iy = sy / 2 - b, iz = sz / 2 - b;
    const rings = [
      [-sz/2, ix*0.86, iy*0.86],
      [-iz,   sx/2,    sy/2],
      [ iz,   sx/2,    sy/2],
      [ sz/2, ix*0.86, iy*0.86],
    ];
    const loop = (w, h) => {
      const c = Math.min(b, w * 0.45, h * 0.45);
      return [
        [w-c, -h], [w, -h+c], [w, h-c], [w-c, h],
        [-w+c, h], [-w, h-c], [-w, -h+c], [-w+c, -h],
      ];
    };
    const rPts = rings.map(([dz, rw, rh]) => loop(rw, rh).map(([x, y]) => [cx + x, cy + y, cz + dz]));
    const N = rPts[0].length;
    for (let r = 0; r < rPts.length - 1; r++) {
      const A = rPts[r], B = rPts[r + 1];
      for (let i = 0; i < N; i++) {
        const j = (i + 1) % N;
        pushTri(pos,nrm,col,mat,A[i],B[i],B[j],color,m);
        pushTri(pos,nrm,col,mat,A[i],B[j],A[j],color,m);
      }
    }
    const cFront = [cx, cy, cz + sz/2], cBack = [cx, cy, cz - sz/2];
    const F = rPts[rPts.length - 1], K = rPts[0];
    for (let i = 0; i < N; i++) {
      const j = (i + 1) % N;
      pushTri(pos,nrm,col,mat,cFront,F[i],F[j],color,m);
      pushTri(pos,nrm,col,mat,cBack,K[j],K[i],color,m);
    }
  }
  // Smooth 360° lathe surface of revolution around Y axis with smooth normals & cylindrical UV mapping
  function pushLathe(pos,nrm,col,mat,rawPts,segs,subdiv,ox,oy,oz,color,m,uv) {
    if (!rawPts || rawPts.length < 2) return;
    const pts = subdiv > 0 ? subdivideProfile(rawPts, subdiv, false) : rawPts;
    const ringCount = pts.length;
    let yMin = Infinity, yMax = -Infinity;
    for (let i = 0; i < ringCount; i++) { if (pts[i][1] < yMin) yMin = pts[i][1]; if (pts[i][1] > yMax) yMax = pts[i][1]; }
    const ySpan = Math.max(0.0001, yMax - yMin);
    const profN = pts.map((_, i) => {
      const p0 = pts[Math.max(0, i - 1)], p1 = pts[Math.min(ringCount - 1, i + 1)];
      const dr = p1[0] - p0[0], dy = p1[1] - p0[1];
      const l = Math.hypot(dr, dy) || 1;
      return [dy / l, -dr / l]; // outward radial + vertical normal
    });
    let rMax = 0.001;
    for (let i = 0; i < ringCount; i++) { if (pts[i][0] > rMax) rMax = pts[i][0]; }
    for (let i = 0; i < ringCount - 1; i++) {
      const [r0, y0] = pts[i], [r1, y1] = pts[i + 1];
      const [nr0, ny0] = profN[i], [nr1, ny1] = profN[i + 1];
      const isFlatCap = Math.abs(r1 - r0) > Math.abs(y1 - y0) * 1.5;
      const v0 = 1.0 - (y0 - yMin) / ySpan, v1 = 1.0 - (y1 - yMin) / ySpan;
      for (let s = 0; s < segs; s++) {
        const u0 = s / segs, u1 = (s + 1) / segs;
        // Counter-clockwise + centered at u=0.5 (facing +Z camera, left-to-right text without mirroring)
        const a0 = (0.5 - u0) * Math.PI * 2 + Math.PI * 0.5;
        const a1 = (0.5 - u1) * Math.PI * 2 + Math.PI * 0.5;
        const c0 = Math.cos(a0), s0 = Math.sin(a0), c1 = Math.cos(a1), s1 = Math.sin(a1);
        const p00 = [ox + r0*c0, oy + y0, oz + r0*s0];
        const p10 = [ox + r0*c1, oy + y0, oz + r0*s1];
        const p11 = [ox + r1*c1, oy + y1, oz + r1*s1];
        const p01 = [ox + r1*c0, oy + y1, oz + r1*s0];
        const n00 = norm([nr0*c0, ny0, nr0*s0]);
        const n10 = norm([nr0*c1, ny0, nr0*s1]);
        const n11 = norm([nr1*c1, ny1, nr1*s1]);
        const n01 = norm([nr1*c0, ny1, nr1*s0]);
        if (isFlatCap) {
          // Planar cap UV so round lid textures / laser date stamps map cleanly!
          const uv00 = [0.5 + (r0*c0)/(2*rMax), 0.5 + (r0*s0)/(2*rMax)];
          const uv01 = [0.5 + (r1*c0)/(2*rMax), 0.5 + (r1*s0)/(2*rMax)];
          const uv11 = [0.5 + (r1*c1)/(2*rMax), 0.5 + (r1*s1)/(2*rMax)];
          const uv10 = [0.5 + (r0*c1)/(2*rMax), 0.5 + (r0*s1)/(2*rMax)];
          pushTriSmooth(pos,nrm,col,mat,p00,p01,p11,n00,n01,n11,color,m,uv,uv00,uv01,uv11);
          pushTriSmooth(pos,nrm,col,mat,p00,p11,p10,n00,n11,n10,color,m,uv,uv00,uv11,uv10);
        } else {
          pushTriSmooth(pos,nrm,col,mat,p00,p01,p11,n00,n01,n11,color,m,uv,[u0,v0],[u0,v1],[u1,v1]);
          pushTriSmooth(pos,nrm,col,mat,p00,p11,p10,n00,n11,n10,color,m,uv,[u0,v0],[u1,v1],[u1,v0]);
        }
      }
    }
  }
  // Extrude 2D profile (array of [z,y]) along X with optional Chaikin subdiv + rounded bevel rings
  function pushExtrudeProfile(pos,nrm,col,mat,rawPts,halfW,color,m,capColor,capM,taperTop=0,yMinTaper=0.55,bevel=0.0,subdiv=0) {
    const pts = subdiv > 0 ? subdivideProfile(rawPts, subdiv, true) : rawPts;
    const wAt = (y) => y > yMinTaper ? halfW * (1 - taperTop * Math.min(1, (y - yMinTaper) / 0.65)) : halfW;
    const N = pts.length;
    let cz=0, cy=0; for (const [z,y] of pts) { cz+=z; cy+=y; } cz/=N; cy/=N;
    const scalePt = (p, f) => [cz + (p[0] - cz) * f, cy + (p[1] - cy) * f];
    const slices = bevel > 0.001
      ? [
          { x: -1.0,  f: 1.0 - bevel * 0.55 },
          { x: -1.0 + bevel * 0.35, f: 1.0 },
          { x:  1.0 - bevel * 0.35, f: 1.0 },
          { x:  1.0,  f: 1.0 - bevel * 0.55 },
        ]
      : [ { x: -1.0, f: 1.0 }, { x: 1.0, f: 1.0 } ];
    const rings = slices.map((sl) => pts.map((p) => {
      const sp = scalePt(p, sl.f);
      return [sl.x * wAt(sp[1]), sp[1], sp[0]];
    }));
    const pushOutward = (a, b, c, outDir, cc, mm) => {
      const e1 = [b[0]-a[0],b[1]-a[1],b[2]-a[2]], e2 = [c[0]-a[0],c[1]-a[1],c[2]-a[2]];
      const nn = norm(cross(e1, e2));
      const dot = nn[0]*outDir[0] + nn[1]*outDir[1] + nn[2]*outDir[2];
      if (dot >= 0) pushTri(pos,nrm,col,mat,a,b,c,cc,mm);
      else pushTri(pos,nrm,col,mat,a,c,b,cc,mm);
    };
    for (let r = 0; r < rings.length - 1; r++) {
      const A = rings[r], B = rings[r + 1];
      for (let i = 0; i < N; i++) {
        const j = (i + 1) % N;
        const midY = (A[i][1] + A[j][1]) * 0.5 - cy;
        const midZ = (A[i][2] + A[j][2]) * 0.5 - cz;
        const outDir = [0, midY, midZ];
        pushOutward(B[i], B[j], A[j], outDir, color, m);
        pushOutward(B[i], A[j], A[i], outDir, color, m);
      }
    }
    const left = rings[0], right = rings[rings.length - 1];
    const cl = [-wAt(cy), cy, cz], cr = [wAt(cy), cy, cz];
    for (let i = 0; i < N; i++) {
      const j = (i + 1) % N;
      pushOutward(cr, right[i], right[j], [1,0,0], capColor||color, capM||m);
      pushOutward(cl, left[i], left[j], [-1,0,0], capColor||color, capM||m);
    }
  }
  function mirrorLastTrisX(pos, nrm, col, mat, startIdx) {
    const len = pos.length;
    for (let i = startIdx; i < len; i += 9) {
      // Mirror triangle vertices & normals across X, reversing winding (swap v1 <-> v2)
      const p0 = [-pos[i], pos[i+1], pos[i+2]];
      const p1 = [-pos[i+6], pos[i+7], pos[i+8]];
      const p2 = [-pos[i+3], pos[i+4], pos[i+5]];
      const n0 = [-nrm[i], nrm[i+1], nrm[i+2]];
      const n1 = [-nrm[i+6], nrm[i+7], nrm[i+8]];
      const n2 = [-nrm[i+3], nrm[i+4], nrm[i+5]];
      pos.push(...p0, ...p1, ...p2);
      nrm.push(...n0, ...n1, ...n2);
      col.push(col[i],col[i+1],col[i+2], col[i+6],col[i+7],col[i+8], col[i+3],col[i+4],col[i+5]);
      mat.push(mat[i],mat[i+1],mat[i+2], mat[i+6],mat[i+7],mat[i+8], mat[i+3],mat[i+4],mat[i+5]);
    }
  }
  function rotateLastTrisY(pos, nrm, col, mat, startIdx, count) {
    if (count <= 1) return;
    const len = pos.length;
    for (let k = 1; k < count; k++) {
      const ang = (k / count) * Math.PI * 2;
      const ca = Math.cos(ang), sa = Math.sin(ang);
      for (let i = startIdx; i < len; i += 3) {
        const x = pos[i], y = pos[i+1], z = pos[i+2];
        pos.push(x*ca + z*sa, y, -x*sa + z*ca);
        const nx = nrm[i], ny = nrm[i+1], nz = nrm[i+2];
        nrm.push(nx*ca + nz*sa, ny, -nx*sa + nz*ca);
        col.push(col[i], col[i+1], col[i+2]);
        mat.push(mat[i], mat[i+1], mat[i+2]);
      }
    }
  }
  function computeBoxUvs(pos, nrm) {
    const nv = pos.length / 3;
    const uv = new Float32Array(nv * 2);
    let minX=1e9,maxX=-1e9,minY=1e9,maxY=-1e9,minZ=1e9,maxZ=-1e9;
    for (let i = 0; i < pos.length; i += 3) {
      if (pos[i]<minX) minX=pos[i]; if (pos[i]>maxX) maxX=pos[i];
      if (pos[i+1]<minY) minY=pos[i+1]; if (pos[i+1]>maxY) maxY=pos[i+1];
      if (pos[i+2]<minZ) minZ=pos[i+2]; if (pos[i+2]>maxZ) maxZ=pos[i+2];
    }
    const sx = Math.max(0.001, maxX - minX), sy = Math.max(0.001, maxY - minY), sz = Math.max(0.001, maxZ - minZ);
    for (let i = 0; i < nv; i++) {
      const px = pos[i*3], py = pos[i*3+1], pz = pos[i*3+2];
      const ax = Math.abs(nrm[i*3]), ay = Math.abs(nrm[i*3+1]), az = Math.abs(nrm[i*3+2]);
      if (ay >= ax && ay >= az) { uv[i*2] = (px - minX) / sx; uv[i*2+1] = (pz - minZ) / sz; }
      else if (ax >= az) { uv[i*2] = (pz - minZ) / sz; uv[i*2+1] = 1.0 - (py - minY) / sy; }
      else { uv[i*2] = (px - minX) / sx; uv[i*2+1] = 1.0 - (py - minY) / sy; }
    }
    return uv;
  }
  // Procedural 3D flat ribbon (Bishop parallel-transport frame, rounded end caps, zero twist/kink!)
  function pushTubeSpiral(pos,nrm,col,mat,ox,oy,oz,orbitR,tubeR,coils,height,segsU,segsV,color,m,uv,ribbonW) {
    const sU = Math.max(36, segsU || 84), sV = Math.max(10, segsV || 16);
    const wMul = Math.max(0.55, ribbonW || 1.05);
    const thMul = ribbonW && ribbonW > 1.3 ? 0.50 : 0.62;
    const isSplash = ribbonW && ribbonW > 1.3;
    const centerAt = (u) => {
      const a = u * Math.PI * 2 * coils;
      const r = orbitR + Math.sin(u * Math.PI * 3.0) * (tubeR * 0.72);
      const y = oy + (u - 0.5) * height + Math.sin(u * Math.PI * 2.0) * 0.07;
      return [ox + Math.cos(a) * r, y, oz + Math.sin(a) * r];
    };
    // Parallel-transport (Bishop) frames along the entire curve — eliminates sudden flips!
    const frames = [];
    for (let i = 0; i <= sU; i++) {
      const u = i / sU;
      const uA = Math.min(0.990, Math.max(0.0, u));
      const c = centerAt(u), cA = centerAt(uA), cB = centerAt(uA + 0.009);
      const t = norm([cB[0]-cA[0], cB[1]-cA[1], cB[2]-cA[2]]);
      let b1;
      if (i === 0) {
        const ref = Math.abs(t[1]) > 0.85 ? [1,0,0] : [0,1,0];
        b1 = norm(cross(t, ref));
      } else {
        const prev = frames[i - 1].b1;
        const proj = prev[0]*t[0] + prev[1]*t[1] + prev[2]*t[2];
        const cand = [prev[0] - t[0]*proj, prev[1] - t[1]*proj, prev[2] - t[2]*proj];
        const len = Math.hypot(cand[0], cand[1], cand[2]);
        b1 = len > 1e-4 ? [cand[0]/len, cand[1]/len, cand[2]/len] : prev;
      }
      const b2 = norm(cross(t, b1));
      frames.push({ c, t, b1, b2 });
    }
    const rScaleAt = (u) => Math.sqrt(Math.max(0.0, Math.sin(u * Math.PI)));
    for (let i = 0; i < sU; i++) {
      const u0 = i / sU, u1 = (i + 1) / sU;
      const f0 = frames[i], f1 = frames[i + 1];
      const waveW = isSplash ? (1.0 + 0.34 * Math.sin(u0 * Math.PI * 5.0)) : 1.0;
      const waveW1 = isSplash ? (1.0 + 0.34 * Math.sin(u1 * Math.PI * 5.0)) : 1.0;
      const sc0 = 0.22 + rScaleAt(u0) * 0.78;
      const sc1 = 0.22 + rScaleAt(u1) * 0.78;
      // Plush glossy liquid / ribbon cross-section
      const w0 = tubeR * wMul * waveW * sc0, th0 = tubeR * thMul * sc0;
      const w1 = tubeR * wMul * waveW1 * sc1, th1 = tubeR * thMul * sc1;
      for (let j = 0; j < sV; j++) {
        const v0 = j / sV, v1 = (j + 1) / sV;
        const a0 = v0 * Math.PI * 2, a1 = v1 * Math.PI * 2;
        const pt = (f, rw, rt, a) => {
          const ca = Math.cos(a), sa = Math.sin(a);
          const ox0 = f.b1[0]*ca*rw + f.b2[0]*sa*rt;
          const oy0 = f.b1[1]*ca*rw + f.b2[1]*sa*rt;
          const oz0 = f.b1[2]*ca*rw + f.b2[2]*sa*rt;
          const n = norm([f.b1[0]*ca/Math.max(0.001,rw) + f.b2[0]*sa/Math.max(0.001,rt), f.b1[1]*ca/Math.max(0.001,rw) + f.b2[1]*sa/Math.max(0.001,rt), f.b1[2]*ca/Math.max(0.001,rw) + f.b2[2]*sa/Math.max(0.001,rt)]);
          return [[f.c[0] + ox0, f.c[1] + oy0, f.c[2] + oz0], n];
        };
        const [p00, n00] = pt(f0, w0, th0, a0), [p10, n10] = pt(f1, w1, th1, a0);
        const [p11, n11] = pt(f1, w1, th1, a1), [p01, n01] = pt(f0, w0, th0, a1);
        pushTriSmooth(pos,nrm,col,mat,p00,p10,p11,n00,n10,n11,color,m,uv,[u0,v0],[u1,v0],[u1,v1]);
        pushTriSmooth(pos,nrm,col,mat,p00,p11,p01,n00,n11,n01,color,m,uv,[u0,v0],[u1,v1],[u0,v1]);
      }
    }
    // Rounded hemispherical end caps (closed waterproof liquid ribbon!)
    const addCap = (f, rw, rt, dir) => {
      const tip = [f.c[0] + f.t[0]*dir*rt*1.2, f.c[1] + f.t[1]*dir*rt*1.2, f.c[2] + f.t[2]*dir*rt*1.2];
      const tn = [f.t[0]*dir, f.t[1]*dir, f.t[2]*dir];
      for (let j = 0; j < sV; j++) {
        const a0 = (j / sV) * Math.PI * 2, a1 = ((j + 1) / sV) * Math.PI * 2;
        const p0 = [f.c[0] + f.b1[0]*Math.cos(a0)*rw + f.b2[0]*Math.sin(a0)*rt, f.c[1] + f.b1[1]*Math.cos(a0)*rw + f.b2[1]*Math.sin(a0)*rt, f.c[2] + f.b1[2]*Math.cos(a0)*rw + f.b2[2]*Math.sin(a0)*rt];
        const p1 = [f.c[0] + f.b1[0]*Math.cos(a1)*rw + f.b2[0]*Math.sin(a1)*rt, f.c[1] + f.b1[1]*Math.cos(a1)*rw + f.b2[1]*Math.sin(a1)*rt, f.c[2] + f.b1[2]*Math.cos(a1)*rw + f.b2[2]*Math.sin(a1)*rt];
        if (dir > 0) pushTriSmooth(pos,nrm,col,mat,p0,p1,tip,tn,tn,tn,color,m,uv,[0.5,0.5],[0.5,0.5],[0.5,0.5]);
        else pushTriSmooth(pos,nrm,col,mat,p1,p0,tip,tn,tn,tn,color,m,uv,[0.5,0.5],[0.5,0.5],[0.5,0.5]);
      }
    };
    addCap(frames[0], tubeR * wMul * 0.22, tubeR * thMul * 0.22, -1);
    addCap(frames[sU], tubeR * wMul * 0.22, tubeR * thMul * 0.22, 1);
  }
  function pushSphere(pos,nrm,col,mat,ox,oy,oz,radius,segs,color,m,uv) {
    const sg = Math.max(10, Math.min(36, segs || 18));
    for (let i = 0; i < sg; i++) {
      const t0 = (i / sg) * Math.PI, t1 = ((i + 1) / sg) * Math.PI;
      for (let j = 0; j < sg; j++) {
        const p0 = (j / sg) * Math.PI * 2, p1 = ((j + 1) / sg) * Math.PI * 2;
        const pt = (t, p) => {
          const nx = Math.sin(t) * Math.cos(p), ny = Math.cos(t), nz = Math.sin(t) * Math.sin(p);
          return [[ox + nx*radius, oy + ny*radius, oz + nz*radius], [nx, ny, nz]];
        };
        const [a, na] = pt(t0, p0), [b, nb] = pt(t0, p1), [c, nc] = pt(t1, p1), [d, nd] = pt(t1, p0);
        pushTriSmooth(pos,nrm,col,mat,a,c,b,na,nc,nb,color,m,uv,[j/sg,i/sg],[(j+1)/sg,(i+1)/sg],[(j+1)/sg,i/sg]);
        pushTriSmooth(pos,nrm,col,mat,a,d,c,na,nd,nc,color,m,uv,[j/sg,i/sg],[j/sg,(i+1)/sg],[(j+1)/sg,(i+1)/sg]);
      }
    }
  }
  function buildAssemblyParts(shapes, paintRgb, S, SIG) {
    const out = [];
    for (const sh of shapes) {
      const pos=[], nrm=[], col=[], mat=[], uv=[];
      const m = MAT_PRESETS[sh.material] || MAT_PRESETS.carpaint;
      const hasMap = !!sh.mapUrl;
      const sc = sh.color ? hexToRgb(sh.color(S, SIG)) : (hasMap ? [1.0, 1.0, 1.0] : (sh.material === "cream" ? [0.98, 0.94, 0.84] : sh.material === "gold" ? [0.98, 0.78, 0.32] : sh.material === "copper" ? [0.92, 0.50, 0.32] : sh.material === "chrome" ? [0.88, 0.91, 0.96] : sh.material === "glass" ? [0.62, 0.88, 1.0] : paintRgb));
      if (sh.op === "lathe") {
        pushLathe(pos, nrm, col, mat, sh.profile, sh.segments, sh.subdiv, sh.pos[0], sh.pos[1], sh.pos[2], sc, m, uv);
      } else if (sh.op === "tube" || sh.op === "swirl" || sh.op === "splash") {
        pushTubeSpiral(pos, nrm, col, mat, sh.pos[0], sh.pos[1], sh.pos[2], sh.orbit ?? 0.92, sh.radius ?? 0.11, sh.coils ?? 2.0, sh.size[1] > 0.1 ? sh.size[1] : 1.15, sh.segments, 14, sc, m, uv, sh.ribbonWidth ?? (sh.op === "splash" ? 1.85 : 1.05));
      } else if (sh.op === "sphere" || sh.op === "drop" || sh.op === "blob") {
        pushSphere(pos, nrm, col, mat, sh.pos[0], sh.pos[1], sh.pos[2], sh.radius ?? 0.09, Math.min(24, sh.segments), sc, m, uv);
        if (sh.op === "blob") {
          for (let i = 0; i < pos.length; i += 3) {
            const dx = pos[i] - sh.pos[0], dy = pos[i+1] - sh.pos[1], dz = pos[i+2] - sh.pos[2];
            const wob = 1.0 + 0.18 * Math.sin(dx * 24.0 + dy * 18.0) * Math.cos(dz * 22.0);
            pos[i] = sh.pos[0] + dx * wob * 1.18;
            pos[i+1] = sh.pos[1] + dy * wob * 0.82;
            pos[i+2] = sh.pos[2] + dz * wob * 1.08;
          }
        }
      } else if (sh.op === "extrude") {
        pushExtrudeProfile(pos, nrm, col, mat, sh.profile, sh.size[0] * 0.5, sc, m, sc, m, 0.08, 0.55, sh.bevel, sh.subdiv);
      } else {
        pushBeveledBox(pos, nrm, col, mat, sh.pos[0], sh.pos[1], sh.pos[2], sh.size[0], sh.size[1], sh.size[2], sh.bevel, sc, m);
      }
      if (sh.mirrorX) mirrorLastTrisX(pos, nrm, col, mat, 0);
      if (sh.radial > 1) rotateLastTrisY(pos, nrm, col, mat, 0, sh.radial);
      let cx=0,cy=0,cz=0,rMax=0.1;
      const nv = pos.length / 3;
      for (let i=0; i<pos.length; i+=3) { cx+=pos[i]; cy+=pos[i+1]; cz+=pos[i+2]; }
      if (nv > 0) { cx/=nv; cy/=nv; cz/=nv; }
      for (let i=0; i<pos.length; i+=3) { rMax = Math.max(rMax, Math.hypot(pos[i]-cx, pos[i+1]-cy, pos[i+2]-cz)); }
      const opacity = sh.opacity ?? (sh.material === "glass" ? 0.34 : 1.0);
      const finalUv = uv.length === nv * 2 ? new Float32Array(uv) : computeBoxUvs(pos, nrm);
      out.push({
        name: sh.name,
        pos: new Float32Array(pos),
        nrm: new Float32Array(nrm),
        col: new Float32Array(col),
        mat: new Float32Array(mat),
        uv: finalUv,
        mapUrl: sh.mapUrl || null,
        roughMapUrl: sh.roughMapUrl || null,
        bumpMapUrl: sh.bumpMapUrl || null,
        capMapUrl: sh.capMapUrl || null,
        onlyHero: !!sh.onlyHero,
        bumpScale: sh.bumpScale ?? 0.65,
        count: nv,
        opacity,
        isGlass: opacity < 0.99 || sh.material === "glass",
        center: [cx, cy, cz],
        radius: rMax * 0.88,
      });
    }
    return out;
  }
  function buildAssembly(shapes, paintRgb, S, SIG) {
    return buildAssemblyParts(shapes, paintRgb, S, SIG);
  }
  function pushWheel(pos,nrm,col,mat,cx,cy,cz,rTire,wTire,accent) {
    const segs = 32, hw = wTire / 2, rRim = rTire * 0.66;
    const tireC = [0.055,0.06,0.07], tireM = [0.05, 0.78, 0.0];
    const rimC = [0.76,0.80,0.86], rimM = [0.95, 0.18, 0.0];
    const discC = [0.35,0.38,0.42], discM = [0.85, 0.35, 0.0];
    const calC = accent, calM = [0.75, 0.22, 0.0];
    const pt = (r, a, dx) => [cx + dx, cy + r*Math.sin(a), cz + r*Math.cos(a)];
    for (let i = 0; i < segs; i++) {
      const a0 = i/segs*Math.PI*2, a1 = (i+1)/segs*Math.PI*2;
      const n0 = [0, Math.sin(a0), Math.cos(a0)], n1 = [0, Math.sin(a1), Math.cos(a1)];
      // Outer tire tread
      pushTriSmooth(pos,nrm,col,mat,pt(rTire,a0,-hw),pt(rTire,a0,hw),pt(rTire,a1,hw),n0,n0,n1,tireC,tireM);
      pushTriSmooth(pos,nrm,col,mat,pt(rTire,a0,-hw),pt(rTire,a1,hw),pt(rTire,a1,-hw),n0,n1,n1,tireC,tireM);
      // Sidewalls
      for (const s of [-1, 1]) {
        const dx = s * hw, nd = [s, 0, 0];
        const o0=pt(rTire,a0,dx), o1=pt(rTire,a1,dx), r0=pt(rRim,a0,dx), r1=pt(rRim,a1,dx);
        if (s > 0) {
          pushTriSmooth(pos,nrm,col,mat,o0,r0,r1,nd,nd,nd,tireC,tireM);
          pushTriSmooth(pos,nrm,col,mat,o0,r1,o1,nd,nd,nd,tireC,tireM);
          pushTriSmooth(pos,nrm,col,mat,pt(rRim*0.92,a0,dx-0.02),pt(rRim*0.92,a1,dx-0.02),pt(rRim,a1,dx),nd,nd,nd,rimC,rimM);
          pushTriSmooth(pos,nrm,col,mat,pt(rRim*0.92,a0,dx-0.02),pt(rRim,a1,dx),pt(rRim,a0,dx),nd,nd,nd,rimC,rimM);
        } else {
          pushTriSmooth(pos,nrm,col,mat,o0,r1,r0,nd,nd,nd,tireC,tireM);
          pushTriSmooth(pos,nrm,col,mat,o0,o1,r1,nd,nd,nd,tireC,tireM);
        }
      }
    }
    const side = cx > 0 ? 1 : -1;
    // Inner brake disc
    for (let i = 0; i < 20; i++) {
      const a0=i/20*Math.PI*2, a1=(i+1)/20*Math.PI*2;
      const dx = side * (hw * 0.25);
      pushTri(pos,nrm,col,mat,[cx+dx,cy,cz],pt(rRim*0.72,a0,dx),pt(rRim*0.72,a1,dx),discC,discM);
    }
    // 5 twin alloy spokes
    const sx = cx + side * (hw * 0.78);
    for (let k = 0; k < 5; k++) {
      const a = k / 5 * Math.PI * 2;
      for (const off of [-0.09, 0.09]) {
        const aa = a + off;
        const p1 = [sx, cy + Math.sin(aa)*rRim*0.92, cz + Math.cos(aa)*rRim*0.92];
        const p0 = [sx, cy + Math.sin(aa)*0.05, cz + Math.cos(aa)*0.05];
        const ny = Math.cos(aa)*0.022, nz = -Math.sin(aa)*0.022;
        pushTri(pos,nrm,col,mat,[sx+side*0.02,p0[1]+ny,p0[2]+nz],[sx+side*0.02,p0[1]-ny,p0[2]-nz],[sx+side*0.02,p1[1]-ny,p1[2]-nz],rimC,rimM);
        pushTri(pos,nrm,col,mat,[sx+side*0.02,p0[1]+ny,p0[2]+nz],[sx+side*0.02,p1[1]-ny,p1[2]-nz],[sx+side*0.02,p1[1]+ny,p1[2]+nz],rimC,rimM);
      }
    }
    // Center hub + caliper
    pushBox(pos,nrm,col,mat,sx,cy,cz,0.05,0.09,0.09,calC,calM,0);
    pushBox(pos,nrm,col,mat,cx+side*(hw*0.4),cy+0.04,cz-0.16,0.06,0.16,0.10,calC,calM,0);
  }
  function makeCar(paintRgb, lightsOn) {
    const pos=[], nrm=[], col=[], mat=[];
    // mat = [metallic, roughness, emissive]
    const bodyM = [0.86, 0.14, 0.0];       // glossy clearcoat carpaint
    const trimC = [0.06, 0.07, 0.09], trimM = [0.35, 0.48, 0.0];
    const glassC = [0.03, 0.05, 0.09], glassM = [0.92, 0.04, 0.0];
    const metalC = [0.72, 0.76, 0.82], metalM = [0.95, 0.18, 0.0];
    const headC = lightsOn ? [0.90, 0.96, 1.0] : [0.22, 0.25, 0.30];
    const headM = [0.1, 0.1, lightsOn ? 3.2 : 0.0];
    const tailC = lightsOn ? [1.0, 0.10, 0.16] : [0.25, 0.04, 0.06];
    const tailM = [0.1, 0.1, lightsOn ? 2.8 : 0.0];

    // Sculpted lower supercar body (Chaikin subdiv + bevel rings!)
    const lowerProfile = [
      [-2.18, 0.28], [-2.22, 0.56], [-2.08, 0.84], [-1.55, 0.90],
      [-0.60, 0.88], [0.65, 0.86], [1.48, 0.74], [2.10, 0.54],
      [2.26, 0.34], [2.12, 0.20], [-2.06, 0.20]
    ];
    pushExtrudeProfile(pos,nrm,col,mat,lowerProfile,0.94,paintRgb,bodyM,paintRgb,bodyM,0.08,0.60,0.10,2);

    // Sculpted fastback cabin greenhouse (dark tinted glass, smooth bevelled curve)
    const cabinProfile = [
      [-1.56, 0.86], [-1.18, 1.12], [-0.45, 1.24], [0.22, 1.22],
      [0.86, 0.84]
    ];
    pushExtrudeProfile(pos,nrm,col,mat,cabinProfile,0.75,glassC,glassM,glassC,glassM,0.22,0.82,0.08,2);

    // Beveled carbon front splitter
    pushBeveledBox(pos,nrm,col,mat,0,0.19,2.14,1.90,0.055,0.32,0.018,trimC,trimM);
    // Side skirts, mirrors, headlights, diffuser fins & exhaust
    for (const s of [-1, 1]) {
      pushBox(pos,nrm,col,mat,s*0.93,0.22,0.0,0.07,0.08,1.98,trimC,trimM,0);
      // Sleek aero side mirrors
      pushBox(pos,nrm,col,mat,s*0.94,0.88,0.56,0.16,0.065,0.14,paintRgb,bodyM,0);
      pushBox(pos,nrm,col,mat,s*0.86,0.85,0.58,0.10,0.04,0.07,trimC,trimM,0);
      // LED headlights (sharp dual blades)
      pushBox(pos,nrm,col,mat,s*0.64,0.56,2.06,0.44,0.05,0.10,headC,headM,0);
      pushBox(pos,nrm,col,mat,s*0.70,0.50,2.13,0.26,0.024,0.06,headC,headM,0);
      // Rear spoiler uprights
      pushBox(pos,nrm,col,mat,s*0.58,0.96,-1.96,0.045,0.24,0.14,trimC,trimM,0);
      // Twin titanium exhaust tips
      pushBox(pos,nrm,col,mat,s*0.44,0.29,-2.22,0.11,0.08,0.12,metalC,metalM,0);
    }
    // Carbon rear GT wing
    pushBox(pos,nrm,col,mat,0,1.08,-2.02,1.84,0.042,0.26,trimC,trimM,0);
    // Full-width LED taillight bar
    pushBox(pos,nrm,col,mat,0,0.73,-2.17,1.62,0.05,0.07,tailC,tailM,0);
    // Rear diffuser fins
    pushBox(pos,nrm,col,mat,0,0.24,-2.16,1.64,0.14,0.18,trimC,trimM,0);
    for (const fx of [-0.55,-0.25,0,0.25,0.55]) {
      pushBox(pos,nrm,col,mat,fx,0.24,-2.24,0.025,0.16,0.12,trimC,trimM,0);
    }
    // Front grille intake
    pushBox(pos,nrm,col,mat,0,0.34,2.21,1.38,0.18,0.10,[0.02,0.025,0.03],[0.1,0.85,0.0],0);

    // 4 sculpted wheels tucked cleanly beneath body width
    for (const [wx, wz, r] of [[-0.86,1.36,0.35],[0.86,1.36,0.35],[-0.87,-1.34,0.37],[0.87,-1.34,0.37]]) {
      pushWheel(pos,nrm,col,mat,wx,r,wz,r,0.28,paintRgb);
    }
    return { pos:new Float32Array(pos), nrm:new Float32Array(nrm), col:new Float32Array(col), mat:new Float32Array(mat), count:pos.length/3 };
  }
  function makeFloor() {
    const pos=[], nrm=[], col=[], mat=[];
    const S = 18;
    const n = [0,1,0], c = [0.06,0.075,0.10], m = [0.35, 0.22, 0.0];
    pushTriSmooth(pos,nrm,col,mat,[-S,0,-S],[-S,0,S],[S,0,S],n,n,n,c,m);
    pushTriSmooth(pos,nrm,col,mat,[-S,0,-S],[S,0,S],[S,0,-S],n,n,n,c,m);
    return { pos:new Float32Array(pos), nrm:new Float32Array(nrm), col:new Float32Array(col), mat:new Float32Array(mat), count:pos.length/3 };
  }
  // Minimal self-contained GLB (glTF 2.0 binary) loader with PBR textures, node hierarchy & bounds checks
  const mat4Ident = () => new Float32Array([1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1]);
  const mat4FromTRS = (t, r, s) => {
    const [x,y,z,w] = r || [0,0,0,1], [sx,sy,sz] = s || [1,1,1], [tx,ty,tz] = t || [0,0,0];
    const x2=x+x, y2=y+y, z2=z+z, xx=x*x2, xy=x*y2, xz=x*z2, yy=y*y2, yz=y*z2, zz=z*z2, wx=w*x2, wy=w*y2, wz=w*z2;
    return new Float32Array([
      (1-(yy+zz))*sx, (xy+wz)*sx, (xz-wy)*sx, 0,
      (xy-wz)*sy, (1-(xx+zz))*sy, (yz+wx)*sy, 0,
      (xz+wy)*sz, (yz-wx)*sz, (1-(xx+yy))*sz, 0,
      tx, ty, tz, 1
    ]);
  };
  const xfPt = (m, v) => [m[0]*v[0]+m[4]*v[1]+m[8]*v[2]+m[12], m[1]*v[0]+m[5]*v[1]+m[9]*v[2]+m[13], m[2]*v[0]+m[6]*v[1]+m[10]*v[2]+m[14]];
  const xfDir = (m, v) => norm([m[0]*v[0]+m[4]*v[1]+m[8]*v[2], m[1]*v[0]+m[5]*v[1]+m[9]*v[2], m[2]*v[0]+m[6]*v[1]+m[10]*v[2]]);
  const isPot = (n) => n > 0 && (n & (n - 1)) === 0;
  function makeSolidTex(gl, rgba) {
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(rgba));
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
    return t;
  }
  function createGlTexFromImage(gl, img, sampler, isSrgb) {
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    const fmt = isSrgb ? (gl.SRGB8_ALPHA8 || gl.RGBA) : gl.RGBA;
    gl.texImage2D(gl.TEXTURE_2D, 0, fmt, gl.RGBA, gl.UNSIGNED_BYTE, img);
    const pot = isPot(img.width) && isPot(img.height);
    if (pot) {
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, (sampler && sampler.wrapS) || gl.REPEAT);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, (sampler && sampler.wrapT) || gl.REPEAT);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    } else {
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    }
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    const aniso = gl.getExtension("EXT_texture_filter_anisotropic") || gl.getExtension("WEBKIT_EXT_texture_filter_anisotropic");
    if (aniso) {
      const maxA = gl.getParameter(aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT) || 4;
      gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(8, maxA));
    }
    return t;
  }
  function matchPartRule(ruleName, partName) {
    const a = String(ruleName || "").toLowerCase(), b = String(partName || "").toLowerCase();
    if (!a || !b) return false;
    if (a.endsWith("*")) return b.startsWith(a.slice(0, -1));
    return a === b || b.includes(a);
  }
  async function parseGlb(buffer, gl, fallbackWhite, fallbackNormal) {
    if (buffer.byteLength < 20) throw new Error("GLB file too small");
    const dv = new DataView(buffer);
    if (dv.getUint32(0, true) !== 0x46546C67) throw new Error("Not a valid .glb binary file");
    if (dv.getUint32(4, true) !== 2) throw new Error("Only glTF 2.0 binary (.glb) is supported");
    const declaredLen = dv.getUint32(8, true);
    const maxLen = Math.min(buffer.byteLength, declaredLen || buffer.byteLength);
    let offset = 12, json = null, bin = null;
    while (offset + 8 <= maxLen) {
      const len = dv.getUint32(offset, true), type = dv.getUint32(offset + 4, true);
      if (offset + 8 + len > maxLen) throw new Error("Corrupted GLB chunk bounds");
      const chunk = new Uint8Array(buffer, offset + 8, len);
      if (type === 0x4E4F534A) json = JSON.parse(new TextDecoder().decode(chunk));
      else if (type === 0x004E4942) bin = buffer.slice(offset + 8, offset + 8 + len);
      offset += 8 + len;
    }
    if (!json || !bin) throw new Error("GLB missing JSON or BIN chunk");
    const getViewSlice = (bvIdx) => {
      const bv = json.bufferViews && json.bufferViews[bvIdx];
      if (!bv) throw new Error("Invalid bufferView index");
      const start = bv.byteOffset || 0, len = bv.byteLength || 0;
      if (start < 0 || len < 0 || start + len > bin.byteLength) throw new Error("bufferView out of bounds");
      return { start, len, stride: bv.byteStride || 0 };
    };
    const getAcc = (idx) => {
      const a = json.accessors && json.accessors[idx];
      if (!a) throw new Error("Invalid accessor index");
      const vs = getViewSlice(a.bufferView);
      const byteOff = vs.start + (a.byteOffset || 0);
      const comps = { SCALAR:1, VEC2:2, VEC3:3, VEC4:4 }[a.type] || 1;
      const bpe = a.componentType === 5126 || a.componentType === 5125 ? 4 : (a.componentType === 5123 ? 2 : 1);
      const stride = vs.stride || comps * bpe;
      if (a.count > 0 && byteOff + (a.count - 1) * stride + comps * bpe > bin.byteLength) {
        throw new Error("Accessor data out of bounds");
      }
      const dvBin = new DataView(bin);
      const out = new Float32Array(a.count * comps);
      const read = (pos) => {
        if (a.componentType === 5126) return dvBin.getFloat32(pos, true);
        if (a.componentType === 5125) return dvBin.getUint32(pos, true);
        if (a.componentType === 5123) return dvBin.getUint16(pos, true);
        return dvBin.getUint8(pos);
      };
      for (let i = 0; i < a.count; i++) {
        for (let c = 0; c < comps; c++) out[i * comps + c] = read(byteOff + i * stride + c * bpe);
      }
      return { data: out, comps, count: a.count };
    };
    // Decode embedded glTF textures
    const texCache = new Map();
    const loadTex = async (texInfo) => {
      if (!texInfo || texInfo.index === undefined) return null;
      if (texCache.has(texInfo.index)) return texCache.get(texInfo.index);
      const tdef = json.textures && json.textures[texInfo.index];
      const idef = tdef && json.images && json.images[tdef.source];
      if (!idef) return null;
      const sampler = tdef.sampler !== undefined && json.samplers ? json.samplers[tdef.sampler] : null;
      let blobUrl = null, srcUrl = null;
      try {
        if (idef.bufferView !== undefined) {
          const vs = getViewSlice(idef.bufferView);
          const bytes = new Uint8Array(bin, vs.start, vs.len);
          blobUrl = URL.createObjectURL(new Blob([bytes], { type: idef.mimeType || "image/png" }));
          srcUrl = blobUrl;
        } else if (typeof idef.uri === "string" && idef.uri.startsWith("data:")) {
          srcUrl = idef.uri;
        }
        if (!srcUrl) return null;
        const img = await new Promise((res, rej) => {
          const im = new Image();
          im.onload = () => res(im);
          im.onerror = () => rej(new Error("Image decode failed"));
          im.src = srcUrl;
        });
        const glTex = createGlTexFromImage(gl, img, sampler);
        texCache.set(texInfo.index, glTex);
        return glTex;
      } catch (_) {
        return null;
      } finally {
        if (blobUrl) URL.revokeObjectURL(blobUrl);
      }
    };
    // Traverse scene node hierarchy
    const rawItems = [];
    let minX=1e9,minY=1e9,minZ=1e9,maxX=-1e9,maxY=-1e9,maxZ=-1e9;
    const visitedNodes = new Set();
    let totalVerts = 0;
    const visitNode = (nodeIdx, parentM) => {
      if (visitedNodes.has(nodeIdx)) return;
      visitedNodes.add(nodeIdx);
      const node = json.nodes && json.nodes[nodeIdx];
      if (!node) return;
      const localM = node.matrix ? new Float32Array(node.matrix) : mat4FromTRS(node.translation, node.rotation, node.scale);
      const worldM = mat4Mul(parentM, localM);
      if (node.mesh !== undefined && json.meshes && json.meshes[node.mesh]) {
        const mesh = json.meshes[node.mesh];
        for (const p of (mesh.primitives || [])) {
          if (p.attributes.POSITION === undefined) continue;
          const P = getAcc(p.attributes.POSITION).data;
          const N = p.attributes.NORMAL !== undefined ? getAcc(p.attributes.NORMAL).data : null;
          const UV = p.attributes.TEXCOORD_0 !== undefined ? getAcc(p.attributes.TEXCOORD_0).data : null;
          const I = p.indices !== undefined ? getAcc(p.indices).data : null;
          const mc = p.material !== undefined && json.materials ? json.materials[p.material] : null;
          const pbr = (mc && mc.pbrMetallicRoughness) || {};
          const partName = node.name || mesh.name || (mc && mc.name) || `part_${rawItems.length + 1}`;
          const bc = pbr.baseColorFactor ? pbr.baseColorFactor.slice(0,3) : [1.0,1.0,1.0];
          const mm = [pbr.metallicFactor ?? (pbr.metallicRoughnessTexture ? 1.0 : 0.25), pbr.roughnessFactor ?? (pbr.metallicRoughnessTexture ? 1.0 : 0.42), 0.0];
          const emFactor = mc && mc.emissiveFactor ? mc.emissiveFactor.slice(0,3) : [0,0,0];
          const count = I ? I.length : P.length / 3;
          totalVerts += count;
          if (totalVerts > 500000) throw new Error("GLB exceeds max vertex budget (500k)");
          const tris = [];
          for (let i = 0; i < count; i += 3) {
            const i0 = I ? I[i] : i, i1 = I ? I[i+1] : i+1, i2 = I ? I[i+2] : i+2;
            const a = xfPt(worldM, [P[i0*3],P[i0*3+1],P[i0*3+2]]);
            const b = xfPt(worldM, [P[i1*3],P[i1*3+1],P[i1*3+2]]);
            const c = xfPt(worldM, [P[i2*3],P[i2*3+1],P[i2*3+2]]);
            for (const v of [a,b,c]) { minX=Math.min(minX,v[0]);minY=Math.min(minY,v[1]);minZ=Math.min(minZ,v[2]);maxX=Math.max(maxX,v[0]);maxY=Math.max(maxY,v[1]);maxZ=Math.max(maxZ,v[2]); }
            const na = N ? xfDir(worldM, [N[i0*3],N[i0*3+1],N[i0*3+2]]) : null;
            const nb = N ? xfDir(worldM, [N[i1*3],N[i1*3+1],N[i1*3+2]]) : null;
            const nc = N ? xfDir(worldM, [N[i2*3],N[i2*3+1],N[i2*3+2]]) : null;
            const uva = UV ? [UV[i0*2],UV[i0*2+1]] : [0,0];
            const uvb = UV ? [UV[i1*2],UV[i1*2+1]] : [0,0];
            const uvc = UV ? [UV[i2*2],UV[i2*2+1]] : [0,0];
            tris.push([a,b,c,na,nb,nc,uva,uvb,uvc]);
          }
          rawItems.push({ partName, bc, mm, emFactor, pbr, mc, tris });
        }
      }
      for (const ch of (node.children || [])) visitNode(ch, worldM);
    };
    const sceneIdx = json.scene ?? 0;
    const rootNodes = (json.scenes && json.scenes[sceneIdx] && json.scenes[sceneIdx].nodes) || (json.nodes ? json.nodes.map((_, i) => i) : []);
    for (const ni of rootNodes) visitNode(ni, mat4Ident());
    if (!rawItems.length) throw new Error("GLB contains no triangle meshes");

    const cx=(minX+maxX)/2, cz=(minZ+maxZ)/2, size=Math.max(maxX-minX,maxY-minY,maxZ-minZ)||1, sc=3.8/size;
    const parts = [];
    for (const item of rawItems) {
      const pos=[], nrm=[], col=[], mat=[], uv=[];
      for (const [a,b,c,na,nb,nc,uva,uvb,uvc] of item.tris) {
        const xa=[(a[0]-cx)*sc,(a[1]-minY)*sc,(a[2]-cz)*sc];
        const xb=[(b[0]-cx)*sc,(b[1]-minY)*sc,(b[2]-cz)*sc];
        const xc=[(c[0]-cx)*sc,(c[1]-minY)*sc,(c[2]-cz)*sc];
        if (na && nb && nc) pushTriSmooth(pos,nrm,col,mat,xa,xb,xc,na,nb,nc,item.bc,item.mm);
        else pushTri(pos,nrm,col,mat,xa,xb,xc,item.bc,item.mm);
        uv.push(...uva, ...uvb, ...uvc);
      }
      const baseTex = await loadTex(item.pbr.baseColorTexture);
      const mrTex = await loadTex(item.pbr.metallicRoughnessTexture);
      const nrmTex = await loadTex(item.mc && item.mc.normalTexture);
      const emTex = await loadTex(item.mc && item.mc.emissiveTexture);
      const badges = [];
      if (baseTex) badges.push("BC");
      if (nrmTex) badges.push("NRM");
      if (mrTex) badges.push("MR");
      if (emTex) badges.push("EM");
      parts.push({
        name: item.partName,
        pos: new Float32Array(pos),
        nrm: new Float32Array(nrm),
        col: new Float32Array(col),
        mat: new Float32Array(mat),
        uv: new Float32Array(uv),
        count: pos.length / 3,
        baseTex: baseTex || fallbackWhite,
        hasBaseTex: !!baseTex,
        mrTex: mrTex || fallbackWhite,
        hasMrTex: !!mrTex,
        nrmTex: nrmTex || fallbackNormal,
        hasNrmTex: !!nrmTex,
        nrmScale: (item.mc && item.mc.normalTexture && item.mc.normalTexture.scale) ?? 1.0,
        emTex: emTex || fallbackWhite,
        hasEmTex: !!emTex,
        emFactor: item.emFactor,
        baseMetal: item.mm[0],
        baseRough: item.mm[1],
        badges,
        visible: true,
        painted: /body|paint|chassis|hull|shell|car/i.test(item.partName),
      });
    }
    return { parts };
  }
  const mat4Persp = (fov,asp,n,f) => { const t=1/Math.tan(fov*Math.PI/360), nf=1/(n-f); return new Float32Array([t/asp,0,0,0, 0,t,0,0, 0,0,(f+n)*nf,-1, 0,0,2*f*n*nf,0]); };
  const mat4Mul = (a,b) => { const o=new Float32Array(16); for (let i=0;i<4;i++) for (let j=0;j<4;j++) o[j*4+i]=a[i]*b[j*4]+a[4+i]*b[j*4+1]+a[8+i]*b[j*4+2]+a[12+i]*b[j*4+3]; return o; };
  const mat4Look = (eye, ctr) => {
    const z=norm([eye[0]-ctr[0],eye[1]-ctr[1],eye[2]-ctr[2]]);
    const x=norm(cross([0,1,0],z)), y=cross(z,x);
    return new Float32Array([x[0],y[0],z[0],0, x[1],y[1],z[1],0, x[2],y[2],z[2],0, -(x[0]*eye[0]+x[1]*eye[1]+x[2]*eye[2]), -(y[0]*eye[0]+y[1]*eye[1]+y[2]*eye[2]), -(z[0]*eye[0]+z[1]*eye[1]+z[2]*eye[2]), 1]);
  };
  const mat4RotY = (a) => { const c=Math.cos(a),s=Math.sin(a); return new Float32Array([c,0,-s,0, 0,1,0,0, s,0,c,0, 0,0,0,1]); };

  const SCENE_VS = `#version 300 es
    in vec3 aPos; in vec3 aNrm; in vec3 aCol; in vec3 aMat; in vec2 aUv;
    uniform mat4 uVP; uniform mat4 uModel; uniform float uTime;
    out vec3 vWPos; out vec3 vLocalPos; out vec3 vNrm; out vec3 vCol; out vec3 vMat; out vec2 vUv;
    void main() {
      vec3 lp = aPos;
      // Subtle living liquid ripple on subsurface cream ribbons & droplets
      if (aMat.z < -0.5) {
        float w = sin(uTime * 1.9 + aPos.x * 3.8 + aPos.z * 3.1) * 0.016 + cos(uTime * 1.3 + aPos.y * 5.2) * 0.010;
        lp += aNrm * w;
      }
      vec4 wp = uModel * vec4(lp, 1.0);
      vLocalPos = aPos;
      vWPos = wp.xyz;
      vNrm = normalize(mat3(uModel) * aNrm);
      vCol = aCol; vMat = aMat; vUv = aUv;
      gl_Position = uVP * wp;
    }`;
  const SCENE_FS = `#version 300 es
    precision highp float;
    in vec3 vWPos; in vec3 vLocalPos; in vec3 vNrm; in vec3 vCol; in vec3 vMat; in vec2 vUv;
    uniform vec3 uCamPos; uniform float uInt; uniform vec3 uAccent;
    uniform float uIsFloor; uniform float uIsCar; uniform float uFloorMode; uniform float uLightsOn; uniform float uGrade; uniform float uEnvMode;
    uniform float uOpacity; uniform float uHoverGlow; uniform float uUseFbo;
    uniform sampler2D uEnvTex; uniform vec3 uCreamCol; uniform float uHasCreamCol;
    uniform sampler2D uCapTex; uniform float uHasCapTex;
    uniform sampler2D uBaseTex; uniform float uHasBaseTex;
    uniform sampler2D uMRTex; uniform float uHasMRTex;
    uniform sampler2D uNrmTex; uniform float uHasNrmTex; uniform float uNrmScale;
    uniform sampler2D uEmTex; uniform float uHasEmTex; uniform vec3 uEmFactor;
    uniform vec3 uPartTint; uniform float uHasPartTint;
    uniform vec3 uPartMat; uniform float uUsePartMat;
    out vec4 frag;
    vec3 perturbNormal(vec3 N, vec3 p, vec2 uv, vec3 mapN) {
      vec3 dp1 = dFdx(p); vec3 dp2 = dFdy(p);
      vec2 duv1 = dFdx(uv); vec2 duv2 = dFdy(uv);
      vec3 dp2perp = cross(dp2, N);
      vec3 dp1perp = cross(N, dp1);
      vec3 T = dp2perp * duv1.x + dp1perp * duv2.x;
      vec3 B = dp2perp * duv1.y + dp1perp * duv2.y;
      float invmax = inversesqrt(max(dot(T, T), dot(B, B)) + 1e-8);
      return normalize(mat3(T * invmax, B * invmax, N) * mapN);
    }
    vec3 sampleEnv(vec3 R, float rough) {
      // Single texture fetch from baked 256x128 high-contrast studio softbox map!
      float u = atan(R.z, R.x) / 6.2831853 + 0.5;
      float v = clamp(R.y * 0.5 + 0.5, 0.02, 0.98);
      vec3 sharp = texture(uEnvTex, vec2(u, v)).rgb;
      if (rough > 0.18) {
        float off = rough * 0.045;
        vec3 blur = (sharp + texture(uEnvTex, vec2(u + off, v)).rgb + texture(uEnvTex, vec2(u - off, v)).rgb + texture(uEnvTex, vec2(u, clamp(v + off * 1.6, 0.02, 0.98))).rgb) * 0.25;
        sharp = mix(sharp, blur, smoothstep(0.18, 0.72, rough));
      }
      return sharp * (uEnvMode > 0.5 ? 1.12 : 1.0);
    }
    void main() {
      vec3 N = normalize(vNrm);
      vec3 V = normalize(uCamPos - vWPos);
      if (dot(N, V) < 0.0) N = -N;
      if (uHasNrmTex > 0.5) {
        vec3 tn = texture(uNrmTex, vUv).xyz * 2.0 - 1.0;
        tn.xy *= uNrmScale;
        N = perturbNormal(N, vWPos, vUv, normalize(tn));
      }
      vec3 R = reflect(-V, N);
      vec3 baseCol = vCol;
      if (uHasBaseTex > 0.5) {
        baseCol *= texture(uBaseTex, vUv).rgb;
      }
      if (uHasPartTint > 0.5) {
        float lum = dot(baseCol, vec3(0.299, 0.587, 0.114));
        baseCol = uHasBaseTex > 0.5 ? mix(baseCol, uPartTint * (0.45 + lum * 0.95), 0.72) : uPartTint;
      }
      float metal = uUsePartMat > 0.5 && uPartMat.x >= 0.0 ? uPartMat.x : vMat.x;
      float rough = uUsePartMat > 0.5 && uPartMat.y >= 0.0 ? uPartMat.y : vMat.y;
      if (uHasCapTex > 0.5 && abs(N.y) > 0.80) {
        vec4 capS = texture(uCapTex, vUv);
        baseCol = mix(baseCol, capS.rgb, capS.a);
        metal *= (1.0 - capS.a * 0.92);
        rough = mix(rough, 0.58, capS.a);
      }
      if (uHasMRTex > 0.5) {
        vec2 mr = texture(uMRTex, vUv).bg;
        metal *= mr.x; rough *= mr.y;
      }
      rough = clamp(rough, 0.04, 1.0);
      vec3 emissive = vMat.z > 0.0 ? baseCol * vMat.z : vec3(0.0);
      float isCream = vMat.z < -0.5 ? 1.0 : 0.0;
      if (uUsePartMat > 0.5 && uPartMat.z >= 0.0) emissive = baseCol * uPartMat.z;
      if (uHasEmTex > 0.5) emissive += pow(texture(uEmTex, vUv).rgb, vec3(2.2)) * (uEmFactor + vec3(0.65));
      else if (max(uEmFactor.r, max(uEmFactor.g, uEmFactor.b)) > 0.001) emissive += uEmFactor * 2.2;
      if (uIsFloor > 0.5) {
        if (uFloorMode > 2.5) discard;
        float dist = length(vWPos.xz);
        float gx = abs(fract(vWPos.x * 1.0) - 0.5);
        float gz = abs(fract(vWPos.z * 1.0) - 0.5);
        float grid = (1.0 - smoothstep(0.0, 0.025, min(gx, gz))) * exp(-dist * 0.18) * (uFloorMode > 0.5 && uFloorMode < 1.5 ? 0.42 : 0.28);
        float shadow = uIsCar > 0.5
          ? smoothstep(0.8, 2.65, length(vec2(vWPos.x * 1.35, vWPos.z * 0.78)))
          : smoothstep(0.35, 2.2, dist);
        if (uFloorMode > 1.5 && uFloorMode < 2.5) {
          float sa = (1.0 - shadow) * 0.58;
          frag = vec4(0.01, 0.015, 0.025, sa);
          return;
        }
        float refl = (uFloorMode < 0.5 ? 0.55 : 0.12) * pow(1.0 - max(dot(N, V), 0.0), 3.0) + 0.08;
        vec3 env = sampleEnv(R, 0.25) * refl * 0.6;
        float beamF = uIsCar * uLightsOn * exp(-pow((vWPos.z - 4.4) * 0.42, 2.0)) * (exp(-pow((abs(vWPos.x) - 0.66) * 1.35, 2.0))) * smoothstep(1.8, 2.7, vWPos.z);
        float tailG = uIsCar * uLightsOn * exp(-pow((vWPos.z + 2.9) * 0.85, 2.0)) * exp(-pow(vWPos.x * 0.68, 2.0)) * 0.55;
        vec3 fcol = (vCol + env) * (0.28 + 0.72 * shadow) + uAccent * grid + vec3(1.1, 1.25, 1.5) * beamF * 1.45 + vec3(1.4, 0.12, 0.18) * tailG;
        fcol = mix(fcol, vec3(0.022, 0.028, 0.045), smoothstep(4.5, 15.0, dist));
        frag = vec4(fcol, 1.0);
        return;
      }
      vec3 L1 = normalize(vec3(3.0, 4.5, 3.8));
      vec3 L2 = normalize(vec3(-3.8, 2.2, -2.5));
      float d1 = max(dot(N, L1), 0.0);
      float d2 = max(dot(N, L2), 0.0) * 0.42;
      float ndv = max(dot(N, V), 0.0);
      float fres = pow(1.0 - ndv, 4.0);
      vec3 env = sampleEnv(R, rough);
      vec3 F0 = mix(vec3(0.04), baseCol, metal);
      vec3 F = F0 + (1.0 - F0) * fres;
      // True energy-conserving PBR: pure metals have 0% white diffuse (crisp dark studio contrast!)
      vec3 liveCream = (isCream > 0.5 && uHasCreamCol > 0.5) ? uCreamCol : baseCol;
      vec3 diff = baseCol * (1.0 - metal) * (0.12 + d1 * 0.88 + d2 * 0.55);
      vec3 spec = env * F * mix(1.45, 0.18, rough);
      // Local-space stamped rings & radial brushed-metal anisotropy (locked to lid even when tilted/instanced!)
      float rCap = length(vLocalPos.xz);
      float lidRings = (metal > 0.65 && abs(N.y) > 0.82) ? (sin(rCap * 96.0) * 0.11) : 0.0;
      float brush = metal > 0.65 ? (sin(vLocalPos.x * 160.0 + vLocalPos.z * 160.0) * 0.03 + sin(vLocalPos.y * 210.0) * 0.02 + lidRings) : 0.0;
      vec3 H1 = normalize(L1 + V);
      vec3 col;
      if (isCream > 0.5) {
        // Balanced creamy SSS: rich warm shadows mixed cleanly with lit base (zero white blowout!)
        float wrap = max(0.0, (dot(N, L1) + 0.42) / 1.42);
        vec3 shadowCol = liveCream * vec3(0.58, 0.46, 0.36);
        vec3 creamBody = mix(shadowCol, liveCream, pow(wrap, 0.88)) * (0.68 + d2 * 0.25);
        float wetSpec = pow(max(dot(N, H1), 0.0), 68.0) * 0.58 + fres * 0.24;
        col = (creamBody + env * fres * 0.22 + vec3(wetSpec)) * uInt + emissive;
      } else {
        float clearcoat = fres * 0.26 * (1.0 - rough * 0.65) + pow(max(dot(N, H1), 0.0), 140.0) * (1.0 - rough * 0.55) * 0.72;
        col = (diff + spec * (0.92 + brush) + vec3(clearcoat)) * uInt + emissive + uAccent * (uHoverGlow * (0.28 + fres * 0.9));
      }
      // Direct-pass ACES Filmic tone-mapping + sRGB encode when post-FBO is skipped (alpha: true / zero-grain!)
      if (uUseFbo < 0.5) {
        vec3 x = max(col * 1.05, vec3(0.0));
        col = clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
        col = pow(col, vec3(1.0 / 2.2));
      }
      float outA = uOpacity < 0.99 ? clamp(uOpacity + fres * 0.52, 0.08, 0.95) : 1.0;
      frag = vec4(col, outA);
    }`;
  const QUAD_VS = `#version 300 es
    in vec2 aPos; out vec2 vUv;
    void main() { vUv = aPos * 0.5 + 0.5; gl_Position = vec4(aPos, 0.0, 1.0); }`;
  const BLUR_FS = `#version 300 es
    precision highp float;
    in vec2 vUv; uniform sampler2D uTex; uniform vec2 uDir; uniform float uThresh;
    out vec4 frag;
    void main() {
      float W[5] = float[](0.227, 0.194, 0.121, 0.054, 0.016);
      vec3 sum = vec3(0.0);
      for (int i = -4; i <= 4; i++) {
        vec3 s = texture(uTex, vUv + uDir * float(i)).rgb;
        if (uThresh > 0.0) { float l = max(s.r, max(s.g, s.b)); s *= smoothstep(uThresh, uThresh + 0.45, l); }
        sum += s * W[abs(i)];
      }
      frag = vec4(sum, 1.0);
    }`;
  const COMP_FS = `#version 300 es
    precision highp float;
    in vec2 vUv; uniform sampler2D uScene; uniform sampler2D uBloom;
    uniform float uExp; uniform float uBloomStr; uniform float uVig; uniform float uGrain;
    uniform float uGrade; uniform float uTime; uniform float uAlpha;
    out vec4 frag;
    // AgX-inspired smooth filmic curve
    vec3 agx(vec3 x) {
      x = max(x * uExp, vec3(0.0));
      vec3 a = x * (x + 0.0245786) - 0.000090537;
      vec3 b = x * (0.983729 * x + 0.4329510) + 0.238081;
      return clamp(a / b, 0.0, 1.0);
    }
    void main() {
      vec4 scenePx = texture(uScene, vUv);
      vec3 s = scenePx.rgb;
      vec3 b = texture(uBloom, vUv).rgb;
      vec3 col = s + b * uBloomStr;
      col = agx(col);
      // Color grading filters
      if (uGrade > 0.5 && uGrade < 1.5) {
        // CINEMATIC teal & orange
        float l = dot(col, vec3(0.299, 0.587, 0.114));
        col = mix(col * vec3(0.84, 0.96, 1.12), col * vec3(1.12, 1.0, 0.88), smoothstep(0.25, 0.8, l));
        col = pow(col, vec3(1.06));
      } else if (uGrade >= 1.5 && uGrade < 2.5) {
        // NEON cyberpunk
        col = pow(col, vec3(1.12)) * vec3(1.08, 0.92, 1.18);
      } else if (uGrade >= 2.5) {
        // NOIR high-contrast monochrome
        float l = dot(col, vec3(0.299, 0.587, 0.114));
        col = vec3(pow(l, 1.28) * 1.15);
      }
      // Vignette + subtle animated film grain (skipped when transparent)
      if (uVig > 0.001) {
        float vig = 1.0 - smoothstep(0.45, 1.18, length(vUv - 0.5) * 1.55) * uVig;
        col *= vig;
      }
      if (uGrain > 0.001) {
        float g = fract(sin(dot(vUv * 1000.0 + uTime * 3.1, vec2(12.9898, 78.233))) * 43758.5453) - 0.5;
        col += g * uGrain;
      }
      frag = vec4(pow(max(col, 0.0), vec3(1.0 / 2.2)), uAlpha > 0.5 ? scenePx.a : 1.0);
    }`;

  function createFBO(gl, w, h, useFloat) {
    const tex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, useFloat ? gl.RGBA16F : gl.RGBA8, w, h, 0, gl.RGBA, useFloat ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const fbo = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    const ok = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    if (!ok) {
      gl.deleteFramebuffer(fbo); gl.deleteTexture(tex);
      return null;
    }
    return { fbo, tex, w, h };
  }
  function makeProgram(gl, vs, fs) {
    const c = (t, s) => {
      const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh);
      if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) { gl.deleteShader(sh); return null; }
      return sh;
    };
    const v = c(gl.VERTEX_SHADER, vs), f = c(gl.FRAGMENT_SHADER, fs);
    if (!v || !f) return null;
    const p = gl.createProgram(); gl.attachShader(p, v); gl.attachShader(p, f); gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) { gl.deleteProgram(p); return null; }
    return p;
  }
  function readSwatches() {
    const found = [];
    document.querySelectorAll("[data-sc-sw-color]").forEach((el) => {
      const c = el.getAttribute("data-sc-sw-color");
      if (c) found.push(c);
    });
    return found.length ? found : PAINTS;
  }

  function initStage(cfg) {
    const host = document.querySelector(`[data-sc-stage="${cfg.id}"]`);
    if (!host) return;
    const canvas = host.querySelector("canvas");
    const gl = canvas.getContext("webgl2", { antialias: true, powerPreference: "high-performance", alpha: true, premultipliedAlpha: false });
    if (!gl) {
      if (!cfg.alpha) host.style.background = "radial-gradient(circle at 50% 42%, color-mix(in srgb, var(--sc-accent,#38BDF8) 22%, transparent), rgba(7,9,15,0.96) 70%)";
      canvas.remove();
      const fb = document.createElement("div");
      fb.style.cssText = "position:absolute;inset:0;display:grid;place-items:center;text-align:center;padding:24px;color:#cbd5e1;font-size:14px;pointer-events:none";
      fb.innerHTML = "<div><strong style=\"color:var(--sc-accent,#2563EB);display:block;margin-bottom:6px\">Fallback 2D Mode</strong>This browser disabled WebGL2 — all UI controls still work.</div>";
      host.appendChild(fb);
      return;
    }
    const hasHalf = !!gl.getExtension("EXT_color_buffer_float");

    const pScene = makeProgram(gl, SCENE_VS, SCENE_FS);
    const pBlur = makeProgram(gl, QUAD_VS, BLUR_FS);
    const pComp = makeProgram(gl, QUAD_VS, COMP_FS);
    if (!pScene) return;
    const uCache = new Map();
    const uLoc = (prog, name) => {
      let m = uCache.get(prog);
      if (!m) { m = new Map(); uCache.set(prog, m); }
      if (m.has(name)) return m.get(name);
      const l = gl.getUniformLocation(prog, name);
      m.set(name, l);
      return l;
    };
    const needPost = (cfg.bloom > 0.001 || cfg.vignette > 0.001 || cfg.grain > 0.001);
    let useFbo = !cfg.alpha && needPost && !!(pBlur && pComp);
    const PALETTE = readSwatches();

    const fallbackWhite = makeSolidTex(gl, [255, 255, 255, 255]);
    const fallbackNormal = makeSolidTex(gl, [128, 128, 255, 255]);
    // Bake a high-contrast 256x128 studio softbox environment once at startup (fast GPU + real tin reflections!)
    const envTex = (() => {
      const W = 256, H = 128, data = new Uint8Array(W * H * 4);
      for (let y = 0; y < H; y++) {
        const v = y / (H - 1);
        for (let x = 0; x < W; x++) {
          const u = x / W;
          // Deep contrast dark studio hall (#090E18)
          let r = 10 + (1 - v) * 8, g = 14 + (1 - v) * 10, b = 26 + (1 - v) * 14;
          // Subtle horizon bounce
          const hor = Math.exp(-Math.pow((v - 0.50) * 9.0, 2));
          r += hor * 48; g += hor * 56; b += hor * 74;
          // 4 crisp vertical softbox strip lamps (classic metallic product lighting!)
          const strip = (cx, w, int, cr, cg, cb) => {
            const d = Math.abs(((u - cx + 1.5) % 1) - 0.5);
            const vy = (v > 0.14 && v < 0.86) ? Math.sin(((v - 0.14) / 0.72) * Math.PI) : 0;
            const s = Math.exp(-Math.pow(d / w, 2)) * vy * int;
            r += s * cr; g += s * cg; b += s * cb;
          };
          strip(0.18, 0.022, 240, 1.0, 0.98, 0.94); // Key crisp vertical strip
          strip(0.42, 0.045, 195, 0.94, 0.97, 1.0); // Broad fill softbox
          strip(0.68, 0.018, 220, 0.78, 0.90, 1.0); // Cool rim strip
          strip(0.88, 0.028, 175, 1.0, 0.90, 0.78); // Warm kicker strip
          // Overhead soft dome
          const top = Math.pow(Math.max(0, (v - 0.74) / 0.26), 1.4) * 170;
          r += top; g += top * 1.02; b += top * 1.06;
          const idx = (y * W + x) * 4;
          data[idx] = Math.min(255, r | 0);
          data[idx + 1] = Math.min(255, g | 0);
          data[idx + 2] = Math.min(255, b | 0);
          data[idx + 3] = 255;
        }
      }
      const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, W, H, 0, gl.RGBA, gl.UNSIGNED_BYTE, data);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      return t;
    })();
    const texCache = new Map();
    let texDirty = false;
    const loadShapeTex = (url, fallback, isSrgb) => {
      if (!url) return null;
      const hit = texCache.get(url);
      if (hit) return hit;
      const rec = { tex: fallback, ready: false };
      texCache.set(url, rec);
      const img = new Image();
      img.crossOrigin = "anonymous";
      img.onload = () => {
        try { rec.tex = createGlTexFromImage(gl, img, null, isSrgb); rec.ready = true; texDirty = true; } catch (_) {}
      };
      img.src = url;
      return rec;
    };

    const makeMeshVao = (m) => {
      const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
      const put = (data, name, sz) => {
        const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
        const loc = gl.getAttribLocation(pScene, name);
        if (loc >= 0) { gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, sz, gl.FLOAT, false, 0, 0); }
      };
      put(m.pos,"aPos",3); put(m.nrm,"aNrm",3); put(m.col,"aCol",3); put(m.mat,"aMat",3);
      put(m.uv || new Float32Array((m.count || 0) * 2), "aUv", 2);
      return { vao, count: m.count };
    };
    const quadVao = gl.createVertexArray(); gl.bindVertexArray(quadVao);
    const qBuf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, qBuf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1,1,-1,-1,1,-1,1,1,-1,1,1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);

    const floorMesh = makeMeshVao(makeFloor());
    let heroMesh = null, assemblyParts = null, builtKey = "", customParts = null, customName = "";
    let hoveredPart = "", selectedPart = "", activeBackend = "WEBGL2";
    // Note: WebGPU rendering backend is not yet implemented; renderer runs on WebGL2 (HDR FBO or direct pass).
    if (window.__MAXEL__) window.__MAXEL__.backend = activeBackend;
    const partsEl = document.querySelector("[data-sc-parts]");

    const renderPartsUi = () => {
      if (!partsEl) return;
      if (!customParts || !customParts.length) { partsEl.hidden = true; return; }
      partsEl.hidden = false;
      partsEl.innerHTML = "";
      const hd = document.createElement("div");
      hd.className = "sc-parts-hd";
      hd.textContent = `GLB PARTS (${customParts.length})`;
      partsEl.appendChild(hd);
      for (const p of customParts) {
        const row = document.createElement("div");
        row.className = "sc-part-row";
        const nm = document.createElement("span");
        nm.className = "sc-part-name";
        nm.title = p.name;
        nm.textContent = p.name;
        const right = document.createElement("div");
        right.className = "sc-part-badges";
        for (const b of p.badges) {
          const sp = document.createElement("span");
          sp.className = "sc-tb"; sp.textContent = b;
          right.appendChild(sp);
        }
        const pb = document.createElement("button");
        pb.type = "button";
        pb.className = "sc-pbtn" + (p.painted ? " on" : "");
        pb.title = "Apply carpaint tint";
        pb.textContent = "P";
        pb.onclick = () => { p.painted = !p.painted; pb.classList.toggle("on", p.painted); };
        const vb = document.createElement("button");
        vb.type = "button";
        vb.className = "sc-pbtn" + (p.visible ? " on" : "");
        vb.title = "Toggle visibility";
        vb.textContent = "V";
        vb.onclick = () => { p.visible = !p.visible; vb.classList.toggle("on", p.visible); };
        right.appendChild(pb); right.appendChild(vb);
        row.appendChild(nm); row.appendChild(right);
        partsEl.appendChild(row);
      }
    };

    const loadGlbFile = async (file) => {
      try {
        const buf = await file.arrayBuffer();
        const parsed = await parseGlb(buf, gl, fallbackWhite, fallbackNormal);
        customParts = parsed.parts.map((pt) => ({ ...pt, gpu: makeMeshVao(pt) }));
        customName = file.name;
        renderPartsUi();
      } catch (err) {
        const msg = document.documentElement.lang === "ru" ? "Не удалось прочитать .glb: " : "Failed to load .glb: ";
        alert(msg + err.message);
      }
    };
    const loadGlbUrl = async (url) => {
      try {
        const res = await fetch(url);
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        const buf = await res.arrayBuffer();
        const parsed = await parseGlb(buf, gl, fallbackWhite, fallbackNormal);
        customParts = parsed.parts.map((pt) => ({ ...pt, gpu: makeMeshVao(pt) }));
        customName = url.split("/").pop() || url;
        renderPartsUi();
      } catch (err) {
        console.warn("[Maxel] Could not auto-load model:", url, err.message);
      }
    };
    if (cfg.modelUrl && location.protocol !== "file:") loadGlbUrl(cfg.modelUrl);
    const dropEl = document.querySelector("[data-sc-drop]");
    window.addEventListener("dragover", (e) => { e.preventDefault(); if (dropEl) dropEl.classList.add("active"); });
    window.addEventListener("dragleave", (e) => { if (!e.relatedTarget && dropEl) dropEl.classList.remove("active"); });
    window.addEventListener("drop", (e) => {
      e.preventDefault(); if (dropEl) dropEl.classList.remove("active");
      const f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
      if (f) loadGlbFile(f);
    });
    const fileInput = document.querySelector("[data-sc-glb-input]");
    if (fileInput) fileInput.addEventListener("change", (e) => { const f = e.target.files[0]; if (f) loadGlbFile(f); });

    let fboScene = null, fboA = null, fboB = null, depthRb = null;
    const resize = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      const w = Math.max(2, Math.floor(host.clientWidth * dpr));
      const h = Math.max(2, Math.floor(host.clientHeight * dpr));
      if (canvas.width === w && canvas.height === h && (fboScene || !useFbo)) return;
      canvas.width = w; canvas.height = h;
      if (!useFbo) return;
      const tryFloat = hasHalf;
      fboScene = createFBO(gl, w, h, tryFloat) || createFBO(gl, w, h, false);
      fboA = createFBO(gl, Math.max(2, w >> 1), Math.max(2, h >> 1), tryFloat) || createFBO(gl, Math.max(2, w >> 1), Math.max(2, h >> 1), false);
      fboB = createFBO(gl, Math.max(2, w >> 1), Math.max(2, h >> 1), tryFloat) || createFBO(gl, Math.max(2, w >> 1), Math.max(2, h >> 1), false);
      if (!fboScene || !fboA || !fboB) {
        useFbo = false;
        activeBackend = "WEBGL2-DIRECT";
        return;
      }
      depthRb = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, depthRb);
      gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fboScene.fbo);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depthRb);
      if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) {
        useFbo = false;
        activeBackend = "WEBGL2-DIRECT";
      }
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    };
    new ResizeObserver(resize).observe(host); resize();

    let yaw = 0.72, vyaw = 0, pitch = 0.22, vpitch = 0, dist = Math.max(6.2, cfg.cam[2] || 6.2), tDist = dist;
    let dragging = false, lx = 0, ly = 0;
    canvas.addEventListener("pointerdown", (e) => { dragging = true; lx = e.clientX; ly = e.clientY; canvas.setPointerCapture(e.pointerId); });
    canvas.addEventListener("pointermove", (e) => { if (!dragging) return; yaw -= (e.clientX - lx) * 0.008; pitch = Math.max(0.06, Math.min(1.05, pitch + (e.clientY - ly) * 0.006)); lx = e.clientX; ly = e.clientY; });
    canvas.addEventListener("pointerup", () => { dragging = false; });
    canvas.addEventListener("click", () => { if (hoveredPart) { selectedPart = (selectedPart === hoveredPart ? "" : hoveredPart); if (window.__MAXEL__) window.__MAXEL__.selectedPart = selectedPart; } });
    canvas.addEventListener("pointercancel", () => { dragging = false; });
    if (!cfg.backdrop) {
      canvas.addEventListener("wheel", (e) => { e.preventDefault(); tDist = Math.max(2.9, Math.min(9.5, tDist + e.deltaY * 0.003)); }, { passive: false });
    }

    const hudTxt = document.querySelector("[data-sc-hud-text]");
    let explodeVal = 0, explodeVel = 0, autoFitDone = false;
    let sX = 0, sY = 0, sZ = 0, sScale = 1, sRotZ = 0, sSpread = 0, lastSigKey = "";
    let lastMultiInst = Math.max(2, cfg.instances || 1);
    let sCream = [0.98, 0.94, 0.84], occCheckLast = 0, isOccluded = false;
    const mat4MulScene = (a, b) => mat4Mul(a, b);
    const makeStageModel = (tx, ty, tz, sc, rz = 0) => {
      const cz = Math.cos(rz), sz = Math.sin(rz);
      return new Float32Array([cz*sc, sz*sc, 0, 0, -sz*sc, cz*sc, 0, 0, 0, 0, sc, 0, tx, ty, tz, 1]);
    };
    let last = performance.now();
    const frame = (now) => {
      if (document.hidden) { last = now; return; }
      // Occlusion cull: skip full-screen 3D render when an opaque full-screen section covers the canvas!
      if (cfg.backdrop && now - occCheckLast > 120) {
        occCheckLast = now;
        const cx = window.innerWidth * 0.5, cy = window.innerHeight * 0.5;
        let blocked = false;
        const secs = document.querySelectorAll("section");
        for (let i = 0; i < secs.length; i++) {
          const r = secs[i].getBoundingClientRect();
          if (r.top <= 4 && r.bottom >= window.innerHeight - 4 && cx >= r.left && cx <= r.right && cy >= r.top && cy <= r.bottom) {
            const cs = getComputedStyle(secs[i]);
            if (cs.zIndex === "0" || cs.zIndex === "1") continue;
            const bg = cs.backgroundColor;
            if (bg && bg !== "transparent" && bg !== "rgba(0, 0, 0, 0)") {
              const m = bg.match(/rgba?\(([^)]+)\)/);
              if (m) {
                const parts = m[1].split(",").map((s) => parseFloat(s.trim()));
                if (parts.length < 4 || parts[3] >= 0.96) { blocked = true; break; }
              }
            }
          }
        }
        isOccluded = blocked;
      }
      if (isOccluded) { last = now; return; }
      const dt = Math.min(0.05, Math.max(0.001, (now - last) / 1000)); last = now;
      const api = window.__MAXEL__ || { state: {}, signals: { scroll:0, px:0, py:0 } };
      const S = api.state, SIG = api.signals;
      const paintIdx = cfg.paint ? Math.abs(Math.floor(cfg.paint(S, SIG))) % PALETTE.length : 0;
      const paintHex = cfg.paint ? PALETTE[paintIdx] : cfg.color(S, SIG);
      const rgb = hexToRgb(paintHex);
      const lightsOn = cfg.lights ? (cfg.lights(S, SIG) ? 1.0 : 0.0) : 1.0;
      const spinning = cfg.spinning ? !!cfg.spinning(S, SIG) : true;
      const gradeIdx = Math.abs(Math.floor(cfg.grade(S, SIG))) % GRADES.length;
      const partTag = hoveredPart || selectedPart;
      if (hudTxt) hudTxt.textContent = `${activeBackend} · ${GRADES[gradeIdx]} · ${customName ? "GLB: " + customName : (partTag ? partTag.toUpperCase() : cfg.mesh.toUpperCase())}`;

      if (!customParts) {
        const key = `${cfg.mesh}:${paintHex}:${lightsOn}`;
        if (key !== builtKey) {
          builtKey = key;
          texDirty = true;
          if (cfg.shapes && cfg.shapes.length > 0) {
            assemblyParts = buildAssembly(cfg.shapes, rgb, S, SIG).map((pt) => ({ ...pt, gpu: makeMeshVao(pt) }));
            heroMesh = null;
          } else {
            assemblyParts = null;
            heroMesh = makeMeshVao(makeCar(rgb, lightsOn > 0.5));
          }
        }
      }

      const mt = (api.motion && api.motion.targets && (api.motion.targets[cfg.mesh] || api.motion.targets["stage"])) || null;
      if (!dragging && spinning && !reduced && !(mt && mt.rotY !== undefined)) yaw += dt * 0.28;
      if (mt && mt.rotY !== undefined && !dragging) yaw += (((mt.rotY * Math.PI) / 180) - yaw) * (1 - Math.exp(-10 * dt));
      if (mt && mt.rotX !== undefined && !dragging) pitch += (Math.max(0.06, Math.min(1.1, (mt.rotX * Math.PI) / 180)) - pitch) * (1 - Math.exp(-10 * dt));
      // Spring-driven explode teardown value (0 = assembled, 1 = exploded)
      const mtExplode = (mt && mt.explode !== undefined) ? (Number(mt.explode) || 0) : 0;
      const stExplode = cfg.explode ? (Number(cfg.explode(S, SIG)) || 0) : 0;
      const targetExplode = Math.max(mtExplode, stExplode);
      explodeVel += ((targetExplode - explodeVal) * 140 - explodeVel * 18) * dt;
      explodeVal += explodeVel * dt;
      if (Math.abs(targetExplode - explodeVal) < 0.001 && Math.abs(explodeVel) < 0.001) explodeVal = targetExplode;
      // Smoothly lerp stage-level x/y/z/scale between motion chapters (zero snaps across boundaries!)
      const tX = (mt && mt.x !== undefined) ? (Number(mt.x) || 0) : 0;
      const tY = (mt && mt.y !== undefined) ? (Number(mt.y) || 0) : 0;
      const tZ = (mt && mt.z !== undefined) ? (Number(mt.z) || 0) : 0;
      const tSc = (mt && mt.scale !== undefined) ? Math.max(0.05, Number(mt.scale) || 1) : 1;
      const tRz = (mt && mt.rotZ !== undefined) ? ((Number(mt.rotZ) || 0) * Math.PI / 180) : 0;
      const kLerp = 1 - Math.exp(-9.0 * dt);
      const floatBob = (cfg.idleFloat && !reduced) ? Math.sin(now * 0.0017) * 0.055 : 0;
      const tiltRy = (cfg.tiltAmt > 0 && !dragging && !reduced) ? SIG.px * cfg.tiltAmt : 0;
      const tiltRx = (cfg.tiltAmt > 0 && !dragging && !reduced) ? -SIG.py * cfg.tiltAmt * 0.55 : 0;
      const effInst = (mt && mt.instances !== undefined) ? Math.max(1, Math.min(5, Math.round(Number(mt.instances) || 1))) : cfg.instances;
      if (effInst > 1) lastMultiInst = effInst;
      const tSpread = effInst > 1 ? 1.0 : 0.0;
      const creamShape = (cfg.shapes || []).find((sh) => sh.material === "cream" && sh.color);
      const tCream = creamShape ? hexToRgb(creamShape.color(S, SIG)) : [0.98, 0.94, 0.84];
      const hasCreamLerp = Math.abs(tCream[0] - sCream[0]) + Math.abs(tCream[1] - sCream[1]) + Math.abs(tCream[2] - sCream[2]) > 0.004;
      const hasSpreadLerp = Math.abs(tSpread - sSpread) > 0.004;
      const hasCreamAnim = !!(cfg.shapes || []).some((sh) => sh.material === "cream") && !reduced;
      sX += (tX - sX) * kLerp; sY += ((tY + floatBob) - sY) * kLerp; sZ += (tZ - sZ) * kLerp; sScale += (tSc - sScale) * kLerp; sRotZ += (tRz - sRotZ) * kLerp;
      const hasMovingMt = cfg.idleFloat || hasCreamAnim || hasCreamLerp || hasSpreadLerp || Math.abs(tX - sX) > 0.002 || Math.abs((tY + floatBob) - sY) > 0.002 || Math.abs(tZ - sZ) > 0.002 || Math.abs(tSc - sScale) > 0.002 || Math.abs(tRz - sRotZ) > 0.002 || Math.abs(explodeVel) > 0.001 || Math.abs(tDist - dist) > 0.002;
      const sigPxQ = cfg.tiltAmt > 0 ? Math.round(SIG.px * 100) : 0;
      const sigPyQ = cfg.tiltAmt > 0 ? Math.round(SIG.py * 100) : 0;
      const sigKey = `${yaw.toFixed(3)}:${pitch.toFixed(3)}:${dist.toFixed(3)}:${SIG.scroll.toFixed(4)}:${sigPxQ}:${sigPyQ}:${gradeIdx}:${paintHex}:${lightsOn}:${explodeVal.toFixed(3)}:${partTag}:${effInst}:${tCream[0].toFixed(2)},${tCream[1].toFixed(2)},${tCream[2].toFixed(2)}`;
      if (!spinning && !dragging && !hasMovingMt && !texDirty && sigKey === lastSigKey) {
        return;
      }
      lastSigKey = sigKey;
      texDirty = false;
      // Auto-frame camera distance to fit the entire assembly or loaded .glb
      if (cfg.fitAuto && !autoFitDone && (assemblyParts || customParts)) {
        const list = customParts || assemblyParts;
        let maxR = 1.2;
        for (const p of list) {
          const d = Math.hypot(p.center ? p.center[0] : 0, (p.center ? p.center[1] : 0.8) - 0.8, p.center ? p.center[2] : 0) + (p.radius || 0.8);
          if (d > maxR) maxR = d;
        }
        const halfFov = Math.max(0.18, (cfg.fov * Math.PI) / 360);
        const fitMult = (cfg.explode || (api.motion && api.motion.hasExplode)) ? 1.18 : 0.92;
        tDist = Math.max(3.6, Math.min(12.0, (maxR / Math.sin(halfFov)) * fitMult));
        dist = tDist;
        autoFitDone = true;
      }
      dist += (tDist - dist) * Math.min(1, dt * 8);
      void vyaw; void vpitch; void MODES;

      const stageXf = makeStageModel(sX, sY, sZ, sScale, sRotZ);
      const effYaw = yaw + tiltRy;
      const effPitch = Math.max(-0.3, Math.min(1.25, pitch + tiltRx));
      sSpread += (tSpread - sSpread) * (1 - Math.exp(-7.5 * dt));
      const drawInst = sSpread > 0.04 ? Math.max(cfg.instances, effInst, lastMultiInst) : 1;
      const instOffsets = drawInst > 1
        ? Array.from({ length: Math.min(5, drawInst) }, (_, k) => {
            const c = (k - (Math.min(5, drawInst) - 1) * 0.5);
            const sp = sSpread;
            return makeStageModel(c * 2.28 * sp, -Math.abs(c) * 0.10 * sp, -Math.abs(c) * 0.88 * sp, Math.max(0.64, 1.0 - Math.abs(c) * 0.16 * sp), 0);
          })
        : [makeStageModel(0, 0, 0, 1, 0)];
      // Smoothly lerp live cream color uniform (zero geometry rebuild when switching tabs!)
      sCream[0] += (tCream[0] - sCream[0]) * kLerp;
      sCream[1] += (tCream[1] - sCream[1]) * kLerp;
      sCream[2] += (tCream[2] - sCream[2]) * kLerp;
      const camX = Math.sin(effYaw) * Math.cos(effPitch) * dist;
      const camY = Math.sin(effPitch) * dist + (cfg.camTarget ? cfg.camTarget[1] : 0.35);
      const camZ = Math.cos(effYaw) * Math.cos(effPitch) * dist;
      const vp = mat4Mul(mat4Persp(cfg.fov, canvas.width / Math.max(1, canvas.height), 0.1, 60), mat4Look([camX, camY, camZ], cfg.camTarget || [0, 0.52, 0]));

      resize();
      // Pass 1: HDR scene (or direct screen pass when FBOs aren't needed / alpha mode)
      gl.bindFramebuffer(gl.FRAMEBUFFER, useFbo && fboScene ? fboScene.fbo : null);
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.enable(gl.DEPTH_TEST);
      if (cfg.alpha) {
        gl.clearColor(0.0, 0.0, 0.0, 0.0);
      } else {
        gl.clearColor(gradeIdx === 2 ? 0.03 : 0.018, 0.022, gradeIdx === 2 ? 0.065 : 0.038, 1.0);
      }
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.useProgram(pScene);
      gl.uniformMatrix4fv(uLoc(pScene, "uVP"), false, vp);
      gl.uniform3f(uLoc(pScene, "uCamPos"), camX, camY, camZ);
      gl.uniform1f(uLoc(pScene, "uInt"), cfg.intensity);
      gl.uniform3fv(uLoc(pScene, "uAccent"), rgb);
      gl.uniform1f(uLoc(pScene, "uLightsOn"), lightsOn);
      gl.uniform1f(uLoc(pScene, "uFloorMode"), cfg.floorMode ?? 0);
      gl.uniform1f(uLoc(pScene, "uEnvMode"), cfg.envMode ? 1.0 : 0.0);
      gl.uniform1f(uLoc(pScene, "uUseFbo"), useFbo ? 1.0 : 0.0);
      gl.uniform1f(uLoc(pScene, "uTime"), now * 0.001);
      gl.uniform3f(uLoc(pScene, "uCreamCol"), sCream[0], sCream[1], sCream[2]);
      gl.uniform1f(uLoc(pScene, "uHasCreamCol"), creamShape ? 1.0 : 0.0);
      gl.uniform1f(uLoc(pScene, "uOpacity"), 1.0);
      gl.uniform1f(uLoc(pScene, "uHoverGlow"), 0.0);
      gl.uniform1f(uLoc(pScene, "uIsCar"), (!customParts && !(cfg.shapes && cfg.shapes.length > 0)) ? 1.0 : 0.0);
      gl.uniform1f(uLoc(pScene, "uGrade"), gradeIdx);

      // Bind fallback textures helper
      const bindTexUnit = (unit, name, tex) => {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.uniform1i(uLoc(pScene, name), unit);
      };
      bindTexUnit(0, "uBaseTex", fallbackWhite);
      bindTexUnit(1, "uMRTex", fallbackWhite);
      bindTexUnit(2, "uNrmTex", fallbackNormal);
      bindTexUnit(3, "uEmTex", fallbackWhite);
      bindTexUnit(4, "uEnvTex", envTex);
      bindTexUnit(5, "uCapTex", fallbackWhite);
      gl.uniform1f(uLoc(pScene, "uHasBaseTex"), 0.0);
      gl.uniform1f(uLoc(pScene, "uHasCapTex"), 0.0);
      gl.uniform1f(uLoc(pScene, "uHasMRTex"), 0.0);
      gl.uniform1f(uLoc(pScene, "uHasNrmTex"), 0.0);
      gl.uniform1f(uLoc(pScene, "uNrmScale"), 1.0);
      gl.uniform1f(uLoc(pScene, "uHasEmTex"), 0.0);
      gl.uniform3f(uLoc(pScene, "uEmFactor"), 0.0, 0.0, 0.0);
      gl.uniform1f(uLoc(pScene, "uHasPartTint"), 0.0);
      gl.uniform3f(uLoc(pScene, "uPartTint"), rgb[0], rgb[1], rgb[2]);
      gl.uniform1f(uLoc(pScene, "uUsePartMat"), 0.0);
      gl.uniform3f(uLoc(pScene, "uPartMat"), -1.0, -1.0, -1.0);

      // Draw reflective showroom floor or alpha-blended shadow-catcher contact shadow
      gl.uniformMatrix4fv(uLoc(pScene, "uModel"), false, mat4RotY(0));
      gl.uniform1f(uLoc(pScene, "uIsFloor"), 1.0);
      if (cfg.floorMode === 2) {
        // Alpha-blended soft contact shadow (works seamlessly on transparent/brand backgrounds!)
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
        gl.depthMask(false);
        gl.uniformMatrix4fv(uLoc(pScene, "uModel"), false, mat4MulScene(stageXf, new Float32Array([1,0,0,0, 0,1,0,0, 0,0,1,0, 0,-0.80,0,1])));
        gl.bindVertexArray(floorMesh.vao); gl.drawArrays(gl.TRIANGLES, 0, floorMesh.count);
        gl.depthMask(true);
        gl.disable(gl.BLEND);
      } else if (cfg.floorMode !== 3) {
        gl.bindVertexArray(floorMesh.vao); gl.drawArrays(gl.TRIANGLES, 0, floorMesh.count);
      }

      // Draw hero car or multi-part textured Blender .glb
      gl.uniform1f(uLoc(pScene, "uIsFloor"), 0.0);
      const partsDraw = (p, rule) => {
        const mt = (api.motion && api.motion.targets && api.motion.targets[p.name]) || null;
        const fw = (rule && rule.follow) || p.follow || null;
        let tx = 0, ty = 0, tz = 0, rx = 0, ry = 0, rz = 0, sc = 1;
        if (fw === "pointer") { ry += SIG.px * 0.55; rx += -SIG.py * 0.35; tx += SIG.px * 0.25; ty += -SIG.py * 0.16; }
        else if (fw === "scroll") { ry += SIG.scroll * Math.PI * 2; ty += SIG.scroll * 0.65; }
        else if (fw === "timer") { const tt = now * 0.001; ry += tt * 1.1; ty += Math.sin(tt * 2.1) * 0.14; }
        if (mt) {
          tx += mt.x || 0; ty += mt.y || 0; tz += mt.z || 0;
          rx += (mt.rotX || 0) * Math.PI / 180;
          ry += (mt.rotY || 0) * Math.PI / 180;
          rz += (mt.rotZ || 0) * Math.PI / 180;
          if (mt.scale !== undefined) sc *= mt.scale;
        }
        const cy = Math.cos(ry), sy = Math.sin(ry), cx = Math.cos(rx), sx = Math.sin(rx);
        return new Float32Array([
          cy*sc, sx*sy*sc, -cx*sy*sc, 0,
          0, cx*sc, sx*sc, 0,
          sy*sc, -sx*cy*sc, cx*cy*sc, 0,
          tx, ty, tz, 1
        ]);
      };
      if (customParts) {
        const rules = cfg.parts || [];
        for (const p of customParts) {
          const rule = rules.find((r) => matchPartRule(r.name, p.name));
          const ruleVis = rule && rule.visible ? !!rule.visible(S, SIG) : true;
          if (!p.visible || !ruleVis) continue;
          gl.uniformMatrix4fv(gl.getUniformLocation(pScene, "uModel"), false, partsDraw(p, rule));
          bindTexUnit(0, "uBaseTex", p.baseTex);
          bindTexUnit(1, "uMRTex", p.mrTex);
          bindTexUnit(2, "uNrmTex", p.nrmTex);
          bindTexUnit(3, "uEmTex", p.emTex);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHasBaseTex"), p.hasBaseTex ? 1.0 : 0.0);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHasMRTex"), p.hasMrTex ? 1.0 : 0.0);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHasNrmTex"), p.hasNrmTex ? 1.0 : 0.0);
          gl.uniform1f(gl.getUniformLocation(pScene, "uNrmScale"), p.nrmScale);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHasEmTex"), p.hasEmTex ? 1.0 : 0.0);
          gl.uniform3f(gl.getUniformLocation(pScene, "uEmFactor"), p.emFactor[0], p.emFactor[1], p.emFactor[2]);
          const ruleTint = rule && rule.color ? hexToRgb(rule.color(S, SIG)) : null;
          if (ruleTint || p.painted) {
            const tc = ruleTint || rgb;
            gl.uniform1f(gl.getUniformLocation(pScene, "uHasPartTint"), 1.0);
            gl.uniform3f(gl.getUniformLocation(pScene, "uPartTint"), tc[0], tc[1], tc[2]);
          } else {
            gl.uniform1f(gl.getUniformLocation(pScene, "uHasPartTint"), 0.0);
          }
          if (rule && (rule.metal || rule.rough || rule.emissive)) {
            const rm = rule.metal ? rule.metal(S, SIG) : -1.0;
            const rr = rule.rough ? rule.rough(S, SIG) : -1.0;
            const re = rule.emissive ? rule.emissive(S, SIG) : -1.0;
            gl.uniform1f(gl.getUniformLocation(pScene, "uUsePartMat"), 1.0);
            gl.uniform3f(gl.getUniformLocation(pScene, "uPartMat"), rm, rr, re);
          } else {
            gl.uniform1f(gl.getUniformLocation(pScene, "uUsePartMat"), 0.0);
          }
          gl.bindVertexArray(p.gpu.vao);
          gl.drawArrays(gl.TRIANGLES, 0, p.gpu.count);
        }
      } else if (assemblyParts) {
        // Screen-space hover picking across named assembly shapes
        const pickPart = () => {
          let best = "", bestZ = 1e9;
          for (const pt of assemblyParts) {
            const c = pt.center;
            const cx0 = vp[0]*c[0]+vp[4]*c[1]+vp[8]*c[2]+vp[12];
            const cy0 = vp[1]*c[0]+vp[5]*c[1]+vp[9]*c[2]+vp[13];
            const cz0 = vp[2]*c[0]+vp[6]*c[1]+vp[10]*c[2]+vp[14];
            const cw0 = vp[3]*c[0]+vp[7]*c[1]+vp[11]*c[2]+vp[15];
            if (cw0 <= 0.1) continue;
            const ndcx = cx0 / cw0, ndcy = cy0 / cw0;
            const sr = (pt.radius / cw0) * 1.45;
            const dx = SIG.px - ndcx, dy = (-SIG.py) - ndcy;
            if (dx*dx + dy*dy <= sr*sr && cz0 < bestZ) { best = pt.name; bestZ = cz0; }
          }
          return best;
        };
        hoveredPart = dragging ? hoveredPart : pickPart();
        canvas.style.cursor = dragging ? "grabbing" : (hoveredPart ? "pointer" : "grab");
        // Symmetric explode displacement around assembly centroid (top lids fly UP, bottom lids fly DOWN!)
        const minY = Math.min(...assemblyParts.map((pt) => (pt.center ? pt.center[1] : 0)));
        const maxY = Math.max(...assemblyParts.map((pt) => (pt.center ? pt.center[1] : 0)));
        const midY = (minY + maxY) * 0.5;
        const exOffsets = assemblyParts.map((pt, idx) => {
          const c = pt.center || [0, midY, 0];
          const dy = c[1] - midY;
          const rankOff = (idx - (assemblyParts.length - 1) * 0.5) * 0.24;
          const yPush = (Math.abs(dy) > 0.08 ? dy * 1.15 : rankOff * 0.5) * explodeVal;
          return [c[0] * explodeVal * 0.82, yPush, c[2] * explodeVal * 0.82];
        });
        const makeShapeModel = (pt, off, idx) => {
          const sh = (cfg.shapes && cfg.shapes[idx]) || null;
          const mt = (api.motion && api.motion.targets && api.motion.targets[pt.name]) || null;
          const fw = (sh && sh.follow) || null;
          let tx = off[0], ty = off[1], tz = off[2], rx = 0, ry = 0, sc = 1;
          if (fw === "pointer") { ry += SIG.px * 0.65; rx += -SIG.py * 0.32; tx += SIG.px * 0.28; ty += -SIG.py * 0.18; }
          else if (fw === "scroll") { ry += SIG.scroll * Math.PI * 2; ty += SIG.scroll * 0.72; }
          else if (fw === "timer") { const tt = now * 0.001; ry += tt * 1.15; ty += Math.sin(tt * 2.2) * 0.16; }
          if (mt) {
            tx += mt.x || 0; ty += mt.y || 0; tz += mt.z || 0;
            rx += (mt.rotX || 0) * Math.PI / 180;
            ry += (mt.rotY || 0) * Math.PI / 180;
            if (mt.scale !== undefined) sc *= mt.scale;
          }
          const c = pt.center || [0, 0, 0];
          const cy = Math.cos(ry), sy = Math.sin(ry), cx = Math.cos(rx), sx = Math.sin(rx);
          const ox = tx + c[0] - (cy*c[0] + sy*c[2])*sc;
          const oy = ty + c[1] - (sx*sy*c[0] + cx*c[1] - sx*cy*c[2])*sc;
          const oz = tz + c[2] - (-cx*sy*c[0] + sx*c[1] + cx*cy*c[2])*sc;
          return new Float32Array([
            cy*sc, sx*sy*sc, -cx*sy*sc, 0,
            0, cx*sc, sx*sc, 0,
            sy*sc, -sx*cy*sc, cx*cy*sc, 0,
            ox, oy, oz, 1
          ]);
        };
        gl.disable(gl.BLEND); gl.depthMask(true);
        const bindShapeMaps = (pt) => {
          const bRec = loadShapeTex(pt.mapUrl, fallbackWhite, true);
          const rRec = loadShapeTex(pt.roughMapUrl, fallbackWhite, false);
          const nRec = loadShapeTex(pt.bumpMapUrl, fallbackNormal, false);
          const cRec = loadShapeTex(pt.capMapUrl, fallbackWhite, true);
          bindTexUnit(0, "uBaseTex", bRec && bRec.ready ? bRec.tex : fallbackWhite);
          bindTexUnit(1, "uMRTex", rRec && rRec.ready ? rRec.tex : fallbackWhite);
          bindTexUnit(2, "uNrmTex", nRec && nRec.ready ? nRec.tex : fallbackNormal);
          bindTexUnit(5, "uCapTex", cRec && cRec.ready ? cRec.tex : fallbackWhite);
          gl.uniform1f(uLoc(pScene, "uHasBaseTex"), bRec && bRec.ready ? 1.0 : 0.0);
          gl.uniform1f(uLoc(pScene, "uHasMRTex"), rRec && rRec.ready ? 1.0 : 0.0);
          gl.uniform1f(uLoc(pScene, "uHasNrmTex"), nRec && nRec.ready ? 1.0 : 0.0);
          gl.uniform1f(uLoc(pScene, "uHasCapTex"), cRec && cRec.ready ? 1.0 : 0.0);
          gl.uniform1f(uLoc(pScene, "uNrmScale"), pt.bumpScale ?? 0.65);
        };
        const heroInstIdx = Math.floor((instOffsets.length - 1) * 0.5);
        for (let k = 0; k < instOffsets.length; k++) {
          const drawXf = mat4MulScene(stageXf, instOffsets[k]);
          const isHeroInst = k === heroInstIdx;
          for (let i = 0; i < assemblyParts.length; i++) {
            const pt = assemblyParts[i];
            if (pt.isGlass || (pt.onlyHero && !isHeroInst)) continue;
            const off = exOffsets[i];
            const hl = (pt.name === hoveredPart || pt.name === selectedPart) ? 0.85 : 0.0;
            bindShapeMaps(pt);
            gl.uniformMatrix4fv(uLoc(pScene, "uModel"), false, mat4MulScene(drawXf, makeShapeModel(pt, off, i)));
            gl.uniform1f(uLoc(pScene, "uOpacity"), 1.0);
            gl.uniform1f(uLoc(pScene, "uHoverGlow"), hl);
            gl.bindVertexArray(pt.gpu.vao); gl.drawArrays(gl.TRIANGLES, 0, pt.gpu.count);
          }
        }
        // Transparent glass pass (real Fresnel see-through blending!)
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
        gl.depthMask(false);
        for (let i = 0; i < assemblyParts.length; i++) {
          const pt = assemblyParts[i];
          if (!pt.isGlass) continue;
          const off = exOffsets[i];
          const hl = (pt.name === hoveredPart || pt.name === selectedPart) ? 0.85 : 0.0;
          bindShapeMaps(pt);
          gl.uniformMatrix4fv(uLoc(pScene, "uModel"), false, mat4MulScene(stageXf, makeShapeModel(pt, off, i)));
          gl.uniform1f(uLoc(pScene, "uOpacity"), pt.opacity);
          gl.uniform1f(uLoc(pScene, "uHoverGlow"), hl);
          gl.bindVertexArray(pt.gpu.vao); gl.drawArrays(gl.TRIANGLES, 0, pt.gpu.count);
        }
        gl.uniformMatrix4fv(uLoc(pScene, "uModel"), false, mat4RotY(0));
        gl.depthMask(true); gl.disable(gl.BLEND);
      } else if (heroMesh) {
        gl.uniformMatrix4fv(uLoc(pScene, "uModel"), false, stageXf);
        gl.bindVertexArray(heroMesh.vao); gl.drawArrays(gl.TRIANGLES, 0, heroMesh.count);
      }

      if (useFbo && fboScene && fboA && fboB) {
        // Pass 2 & 3: Bright-pass + separable Gaussian Bloom
        gl.disable(gl.DEPTH_TEST);
        gl.useProgram(pBlur); gl.bindVertexArray(quadVao);
        gl.activeTexture(gl.TEXTURE0);
        gl.uniform1i(gl.getUniformLocation(pBlur, "uTex"), 0);
        gl.bindFramebuffer(gl.FRAMEBUFFER, fboA.fbo);
        gl.viewport(0, 0, fboA.w, fboA.h);
        gl.bindTexture(gl.TEXTURE_2D, fboScene.tex);
        gl.uniform2f(gl.getUniformLocation(pBlur, "uDir"), 1.8 / fboA.w, 0.0);
        gl.uniform1f(gl.getUniformLocation(pBlur, "uThresh"), 1.35);
        gl.drawArrays(gl.TRIANGLES, 0, 6);

        gl.bindFramebuffer(gl.FRAMEBUFFER, fboB.fbo);
        gl.bindTexture(gl.TEXTURE_2D, fboA.tex);
        gl.uniform2f(gl.getUniformLocation(pBlur, "uDir"), 0.0, 1.8 / fboB.h);
        gl.uniform1f(gl.getUniformLocation(pBlur, "uThresh"), 0.0);
        gl.drawArrays(gl.TRIANGLES, 0, 6);

        // Pass 4: Composite + AgX + Grade + Vignette + Film Grain
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, canvas.width, canvas.height);
        gl.useProgram(pComp);
        gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, fboScene.tex);
        gl.uniform1i(gl.getUniformLocation(pComp, "uScene"), 0);
        gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, fboB.tex);
        gl.uniform1i(gl.getUniformLocation(pComp, "uBloom"), 1);
        gl.uniform1f(gl.getUniformLocation(pComp, "uExp"), cfg.exposure);
        gl.uniform1f(gl.getUniformLocation(pComp, "uBloomStr"), gradeIdx === 2 ? cfg.bloom * 1.45 : cfg.bloom);
        gl.uniform1f(gl.getUniformLocation(pComp, "uVig"), cfg.vignette);
        gl.uniform1f(gl.getUniformLocation(pComp, "uGrain"), cfg.grain);
        gl.uniform1f(gl.getUniformLocation(pComp, "uGrade"), gradeIdx);
        gl.uniform1f(gl.getUniformLocation(pComp, "uTime"), now * 0.001);
        gl.uniform1f(gl.getUniformLocation(pComp, "uAlpha"), cfg.alpha ? 1.0 : 0.0);
        gl.drawArrays(gl.TRIANGLES, 0, 6);
      }

    };
    if (window.__MAXEL_TICK__) window.__MAXEL_TICK__(frame);
    else { const loop = (t) => { frame(t); requestAnimationFrame(loop); }; requestAnimationFrame(loop); }
  }
  const boot = () => STAGES.forEach(initStage);
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot); else boot();
})();
"##;

pub const MINI3D_RUNTIME_JS: &str = r##"(() => {
  // Single-context Multi-Viewport WebGL2 PBR renderer for all [data-sc-mini3d] cards (0 context limit!)
  const boot = () => {
    if (!document.querySelector("[data-sc-mini3d]")) return;
    const canvas = document.createElement("canvas");
    canvas.setAttribute("aria-hidden", "true");
    canvas.style.cssText = "position:fixed;inset:0;width:100vw;height:100vh;pointer-events:none;z-index:15";
    document.body.appendChild(canvas);
    const gl = canvas.getContext("webgl2", { antialias: true, alpha: true, premultipliedAlpha: false, powerPreference: "high-performance" });
    if (!gl) { canvas.remove(); return; }

    const VS = `#version 300 es
      in vec3 aPos; in vec3 aNrm;
      uniform mat4 uMVP; uniform mat4 uModel;
      out vec3 vNrm; out vec3 vWPos;
      void main() {
        vec4 wp = uModel * vec4(aPos, 1.0);
        vWPos = wp.xyz; vNrm = normalize(mat3(uModel) * aNrm);
        gl_Position = uMVP * vec4(aPos, 1.0);
      }`;
    const FS = `#version 300 es
      precision highp float;
      in vec3 vNrm; in vec3 vWPos;
      uniform vec3 uColor; uniform vec3 uMat; uniform float uAlpha; uniform float uLight;
      out vec4 frag;
      void main() {
        vec3 N = normalize(vNrm);
        vec3 V = normalize(vec3(0.0, 0.25, 3.2) - vWPos);
        if (dot(N, V) < 0.0) N = -N;
        vec3 L1 = normalize(vec3(2.4, 3.6, 2.8));
        vec3 L2 = normalize(vec3(-2.6, 1.4, -1.8));
        float d1 = max(dot(N, L1), 0.0);
        float d2 = max(dot(N, L2), 0.0) * (uLight > 0.5 ? 0.72 : 0.45);
        float ndv = max(dot(N, V), 0.0);
        float fres = pow(1.0 - ndv, 3.2);
        float spec = pow(max(dot(N, normalize(L1 + V)), 0.0), mix(18.0, 120.0, 1.0 - uMat.y)) * (1.2 - uMat.y * 0.6);
        float rim = fres * (0.75 + uMat.x * 0.65);
        float amb = uLight > 0.5 ? 0.48 : 0.24;
        vec3 base = uColor * (amb + d1 * 0.92 + d2);
        vec3 col = base * (1.0 - uMat.x * 0.35) + mix(vec3(1.0), uColor, 0.45) * (spec + rim) + uColor * uMat.z * 0.38;
        col = col / (col + vec3(0.75)) * (uLight > 0.5 ? 1.62 : 1.45);
        float a = uAlpha < 0.99 ? clamp(uAlpha + fres * 0.55, 0.16, 0.96) : 1.0;
        frag = vec4(pow(max(col, 0.0), vec3(1.0 / 2.2)), a);
      }`;
    const comp = (t, s) => { const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh); return sh; };
    const prog = gl.createProgram();
    gl.attachShader(prog, comp(gl.VERTEX_SHADER, VS));
    gl.attachShader(prog, comp(gl.FRAGMENT_SHADER, FS));
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) { canvas.remove(); return; }

    const norm = (v) => { const l = Math.hypot(v[0], v[1], v[2]) || 1; return [v[0]/l, v[1]/l, v[2]/l]; };
    const pushQuad = (pos, nrm, a, b, c, d, na, nb, nc, nd) => {
      pos.push(...a, ...b, ...c, ...a, ...c, ...d);
      nrm.push(...na, ...nb, ...nc, ...na, ...nc, ...nd);
    };
    const makeSphere = (segs = 28, r = 0.85, sy = 1.0) => {
      const pos = [], nrm = [];
      for (let i = 0; i < segs; i++) {
        const t0 = (i / segs) * Math.PI, t1 = ((i + 1) / segs) * Math.PI;
        for (let j = 0; j < segs; j++) {
          const p0 = (j / segs) * Math.PI * 2, p1 = ((j + 1) / segs) * Math.PI * 2;
          const pt = (t, p) => {
            const nx = Math.sin(t) * Math.cos(p), ny = Math.cos(t), nz = Math.sin(t) * Math.sin(p);
            return [[nx * r, ny * r * sy, nz * r], norm([nx, ny / sy, nz])];
          };
          const [a, na] = pt(t0, p0), [b, nb] = pt(t0, p1), [c, nc] = pt(t1, p1), [d, nd] = pt(t1, p0);
          pushQuad(pos, nrm, a, b, c, d, na, nb, nc, nd);
        }
      }
      return { pos, nrm };
    };
    const makeTorus = (R = 0.72, r = 0.24, sU = 40, sV = 20) => {
      const pos = [], nrm = [];
      for (let i = 0; i < sU; i++) {
        const u0 = (i / sU) * Math.PI * 2, u1 = ((i + 1) / sU) * Math.PI * 2;
        for (let j = 0; j < sV; j++) {
          const v0 = (j / sV) * Math.PI * 2, v1 = ((j + 1) / sV) * Math.PI * 2;
          const pt = (u, v) => {
            const cu = Math.cos(u), su = Math.sin(u), cv = Math.cos(v), sv = Math.sin(v);
            return [[(R + r * cv) * cu, r * sv, (R + r * cv) * su], norm([cv * cu, sv, cv * su])];
          };
          const [a, na] = pt(u0, v0), [b, nb] = pt(u1, v0), [c, nc] = pt(u1, v1), [d, nd] = pt(u0, v1);
          pushQuad(pos, nrm, a, b, c, d, na, nb, nc, nd);
        }
      }
      return { pos, nrm };
    };
    const makePrism = (sides = 6, r = 0.76, h = 1.05) => {
      const pos = [], nrm = [];
      const addTri = (a, b, c) => {
        const e1 = [b[0]-a[0], b[1]-a[1], b[2]-a[2]], e2 = [c[0]-a[0], c[1]-a[1], c[2]-a[2]];
        const n = norm([e1[1]*e2[2]-e1[2]*e2[1], e1[2]*e2[0]-e1[0]*e2[2], e1[0]*e2[1]-e1[1]*e2[0]]);
        pos.push(...a, ...b, ...c); nrm.push(...n, ...n, ...n);
      };
      const top = [0, h, 0], bot = [0, -h, 0];
      for (let i = 0; i < sides; i++) {
        const a0 = (i / sides) * Math.PI * 2, a1 = ((i + 1) / sides) * Math.PI * 2;
        const p0 = [Math.cos(a0)*r, h*0.32, Math.sin(a0)*r], p1 = [Math.cos(a1)*r, h*0.32, Math.sin(a1)*r];
        const q0 = [Math.cos(a0)*r, -h*0.32, Math.sin(a0)*r], q1 = [Math.cos(a1)*r, -h*0.32, Math.sin(a1)*r];
        addTri(top, p1, p0); addTri(bot, q0, q1);
        addTri(p0, p1, q1); addTri(p0, q1, q0);
      }
      return { pos, nrm };
    };
    const makeVao = (m) => {
      const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
      const put = (data, name) => {
        const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b);
        gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(data), gl.STATIC_DRAW);
        const loc = gl.getAttribLocation(prog, name);
        if (loc >= 0) { gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, 3, gl.FLOAT, false, 0, 0); }
      };
      put(m.pos, "aPos"); put(m.nrm, "aNrm");
      return { vao, count: m.pos.length / 3 };
    };
    const makeMiniLathe = (rawPts, segs = 36) => {
      const pos = [], nrm = [];
      const pn = rawPts.map((_, i) => {
        const a = rawPts[Math.max(0, i - 1)], b = rawPts[Math.min(rawPts.length - 1, i + 1)];
        const dr = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dr, dy) || 1;
        return [dy / l, -dr / l];
      });
      for (let i = 0; i < rawPts.length - 1; i++) {
        const [r0, y0] = rawPts[i], [r1, y1] = rawPts[i + 1];
        const [nr0, ny0] = pn[i], [nr1, ny1] = pn[i + 1];
        for (let s = 0; s < segs; s++) {
          const a0 = (s / segs) * Math.PI * 2, a1 = ((s + 1) / segs) * Math.PI * 2;
          const c0 = Math.cos(a0), s0 = Math.sin(a0), c1 = Math.cos(a1), s1 = Math.sin(a1);
          pushQuad(pos, nrm,
            [r0*c0, y0, r0*s0], [r1*c0, y1, r1*s0], [r1*c1, y1, r1*s1], [r0*c1, y0, r0*s1],
            norm([nr0*c0, ny0, nr0*s0]), norm([nr1*c0, ny1, nr1*s0]), norm([nr1*c1, ny1, nr1*s1]), norm([nr0*c1, ny0, nr0*s1]));
        }
      }
      return { pos, nrm };
    };
    const makeSwirl = (sU = 64, sV = 12) => {
      const pos = [], nrm = [];
      const centerAt = (u) => {
        const p = 2, q = 3, r = Math.cos(q * u) + 2.0;
        return [r * Math.cos(p * u) * 0.25, Math.sin(q * u) * 0.22, r * Math.sin(p * u) * 0.25];
      };
      for (let i = 0; i < sU; i++) {
        const u0 = (i / sU) * Math.PI * 2, u1 = ((i + 1) / sU) * Math.PI * 2;
        const c0 = centerAt(u0), c1 = centerAt(u1);
        const t0 = norm([centerAt(u0 + 0.02)[0]-c0[0], centerAt(u0 + 0.02)[1]-c0[1], centerAt(u0 + 0.02)[2]-c0[2]]);
        const t1 = norm([centerAt(u1 + 0.02)[0]-c1[0], centerAt(u1 + 0.02)[1]-c1[1], centerAt(u1 + 0.02)[2]-c1[2]]);
        const basis = (t) => {
          const up = Math.abs(t[1]) > 0.9 ? [1,0,0] : [0,1,0];
          const b1 = norm([t[1]*up[2]-t[2]*up[1], t[2]*up[0]-t[0]*up[2], t[0]*up[1]-t[1]*up[0]]);
          const b2 = norm([t[1]*b1[2]-t[2]*b1[1], t[2]*b1[0]-t[0]*b1[2], t[0]*b1[1]-t[1]*b1[0]]);
          return [b1, b2];
        };
        const [a1, a2] = basis(t0), [b1, b2] = basis(t1);
        const R = 0.13;
        for (let j = 0; j < sV; j++) {
          const v0 = (j / sV) * Math.PI * 2, v1 = ((j + 1) / sV) * Math.PI * 2;
          const pt = (c, e1, e2, v) => {
            const cv = Math.cos(v), sv = Math.sin(v);
            const n = norm([e1[0]*cv + e2[0]*sv, e1[1]*cv + e2[1]*sv, e1[2]*cv + e2[2]*sv]);
            return [[c[0] + n[0]*R, c[1] + n[1]*R, c[2] + n[2]*R], n];
          };
          const [p00, n00] = pt(c0, a1, a2, v0), [p10, n10] = pt(c1, b1, b2, v0);
          const [p11, n11] = pt(c1, b1, b2, v1), [p01, n01] = pt(c0, a1, a2, v1);
          pushQuad(pos, nrm, p00, p10, p11, p01, n00, n10, n11, n01);
        }
      }
      return { pos, nrm };
    };
    const makeMiniBox = (sx = 0.92, sy = 0.92, sz = 0.92) => {
      const pos = [], nrm = [];
      const hx = sx/2, hy = sy/2, hz = sz/2;
      const faces = [
        [[-hx,-hy,hz],[hx,-hy,hz],[hx,hy,hz],[-hx,hy,hz],[0,0,1]],
        [[hx,-hy,-hz],[-hx,-hy,-hz],[-hx,hy,-hz],[hx,hy,-hz],[0,0,-1]],
        [[hx,-hy,hz],[hx,-hy,-hz],[hx,hy,-hz],[hx,hy,hz],[1,0,0]],
        [[-hx,-hy,-hz],[-hx,-hy,hz],[-hx,hy,hz],[-hx,hy,-hz],[-1,0,0]],
        [[-hx,hy,hz],[hx,hy,hz],[hx,hy,-hz],[-hx,hy,-hz],[0,1,0]],
        [[-hx,-hy,-hz],[hx,-hy,-hz],[hx,-hy,hz],[-hx,-hy,hz],[0,-1,0]],
      ];
      for (const [a,b,c,d,n] of faces) pushQuad(pos, nrm, a, b, c, d, n, n, n, n);
      return { pos, nrm };
    };
    const meshes = {
      orb: makeVao(makeSphere(28, 0.80, 1.0)),
      capsule: makeVao(makeSphere(28, 0.56, 1.48)),
      ring: makeVao(makeTorus(0.72, 0.23, 44, 22)),
      prism: makeVao(makePrism(6, 0.72, 0.96)),
      core: makeVao(makePrism(8, 0.68, 0.86)),
      can: makeVao(makeMiniLathe([[0,-0.68],[0.54,-0.68],[0.58,-0.62],[0.55,-0.56],[0.55,0.56],[0.58,0.62],[0.54,0.68],[0,0.68]], 40)),
      lid: makeVao(makeMiniLathe([[0,-0.08],[0.64,-0.08],[0.68,-0.02],[0.68,0.06],[0.63,0.10],[0.54,0.08],[0.54,0.04],[0,0.04]], 40)),
      bottle: makeVao(makeMiniLathe([[0,-0.78],[0.42,-0.78],[0.46,-0.70],[0.46,0.08],[0.36,0.34],[0.18,0.52],[0.18,0.74],[0.22,0.78],[0,0.78]], 36)),
      box: makeVao(makeMiniBox(0.95, 0.95, 0.95)),
      swirl: makeVao(makeSwirl(64, 12)),
      ribbon: makeVao(makeSwirl(64, 12)),
    };
    const mats = {
      glass: [0.85, 0.06, 0.2, 0.42],
      gold: [0.96, 0.14, 0.05, 1.0],
      chrome: [0.98, 0.08, 0.05, 1.0],
      emissive: [0.25, 0.18, 1.2, 1.0],
      carpaint: [0.82, 0.16, 0.08, 1.0],
    };
    const hexRgb = (h) => {
      const s = String(h || "#38BDF8").replace("#", "");
      const f = s.length === 3 ? s.split("").map((c) => c + c).join("") : s;
      const n = parseInt(f, 16) || 0x38bdf8;
      return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
    };
    const mat4Mul = (a, b) => {
      const o = new Float32Array(16);
      for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) o[j*4+i] = a[i]*b[j*4] + a[4+i]*b[j*4+1] + a[8+i]*b[j*4+2] + a[12+i]*b[j*4+3];
      return o;
    };
    const mat4Persp = (fov, asp) => {
      const t = 1 / Math.tan(fov * Math.PI / 360), n = 0.1, f = 20, nf = 1 / (n - f);
      return new Float32Array([t/asp,0,0,0, 0,t,0,0, 0,0,(f+n)*nf,-1, 0,0,2*f*n*nf,0]);
    };
    const mat4Model = (ry, rx, s) => {
      const cy = Math.cos(ry), sy = Math.sin(ry), cx = Math.cos(rx), sx = Math.sin(rx);
      return new Float32Array([cy*s, sx*sy*s, -cx*sy*s, 0, 0, cx*s, sx*s, 0, sy*s, -sx*cy*s, cx*cy*s, 0, 0, 0, -2.95, 1]);
    };

    // Per-widget drag-to-rotate state with smooth inertia (touch + mouse!)
    const dragMap = new WeakMap();
    const getDrag = (el) => {
      let st = dragMap.get(el);
      if (st) return st;
      st = { ry: 0, rx: 0, vry: 0, vrx: 0, down: false, lx: 0, ly: 0 };
      el.style.cursor = "grab";
      el.style.touchAction = "none";
      el.addEventListener("pointerdown", (e) => {
        st.down = true; st.lx = e.clientX; st.ly = e.clientY;
        el.style.cursor = "grabbing";
        try { el.setPointerCapture(e.pointerId); } catch (_) {}
      });
      el.addEventListener("pointermove", (e) => {
        if (!st.down) return;
        const dx = e.clientX - st.lx, dy = e.clientY - st.ly;
        st.lx = e.clientX; st.ly = e.clientY;
        st.vry = dx * 0.014; st.vrx = dy * 0.012;
        st.ry += st.vry; st.rx = Math.max(-1.1, Math.min(1.1, st.rx + st.vrx));
      });
      const up = () => {
        if (!st.down) return;
        st.down = false; el.style.cursor = "grab";
        const api = window.__MAXEL__;
        if (api && api.analytics) api.analytics.track("mini3d_rotate", { mesh: el.getAttribute("data-sc-mesh") || "orb" });
      };
      el.addEventListener("pointerup", up);
      el.addEventListener("pointercancel", up);
      dragMap.set(el, st);
      return st;
    };

    const uM = gl.getUniformLocation(prog, "uModel"), uMVP = gl.getUniformLocation(prog, "uMVP"), uCol = gl.getUniformLocation(prog, "uColor"), uMat = gl.getUniformLocation(prog, "uMat"), uAl = gl.getUniformLocation(prog, "uAlpha"), uLi = gl.getUniformLocation(prog, "uLight");
    const draw = (now) => {
      if (document.hidden) { return; }
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      const vw = Math.max(2, canvas.clientWidth || window.innerWidth);
      const vh = Math.max(2, canvas.clientHeight || window.innerHeight);
      const cw = Math.max(2, Math.floor(vw * dpr));
      const ch = Math.max(2, Math.floor(vh * dpr));
      if (canvas.width !== cw || canvas.height !== ch) { canvas.width = cw; canvas.height = ch; }
      const api = window.__MAXEL__ || { signals: { px: 0, py: 0, scroll: 0 } };
      const SIG = api.signals || { px: 0, py: 0, scroll: 0 };
      const hasModal = !!document.querySelector(".sc-expand-ov.open");
      canvas.style.zIndex = hasModal ? "1005" : "15";

      gl.disable(gl.SCISSOR_TEST);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.enable(gl.SCISSOR_TEST);
      gl.enable(gl.DEPTH_TEST);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      gl.useProgram(prog);

      let anyVisible = false;
      const els = document.querySelectorAll(hasModal ? ".sc-expand-ov [data-sc-mini3d]" : "[data-sc-mini3d]");
      const t = now * 0.001;
      for (const el of els) {
        if (!hasModal && el.closest(".sc-expand-ov")) continue;
        const r = el.getBoundingClientRect();
        if (r.width < 8 || r.height < 8 || r.bottom < 0 || r.top > vh || r.right < 0 || r.left > vw) continue;
        anyVisible = true;
        const x = Math.floor(r.left * dpr), y = Math.floor((vh - r.bottom) * dpr);
        const w = Math.max(2, Math.floor(r.width * dpr)), h = Math.max(2, Math.floor(r.height * dpr));
        gl.viewport(x, y, w, h);
        gl.scissor(x, y, w, h);
        const mesh = meshes[el.getAttribute("data-sc-mesh")] || meshes.orb;
        const col = hexRgb(el.getAttribute("data-sc-color"));
        const mp = mats[el.getAttribute("data-sc-mat")] || mats.glass;
        const fw = el.getAttribute("data-sc-follow") || "pointer";
        const ds = getDrag(el);
        if (!ds.down) { ds.ry += ds.vry; ds.rx = Math.max(-1.1, Math.min(1.1, ds.rx + ds.vrx)); ds.vry *= 0.92; ds.vrx *= 0.92; }
        let ry = t * 0.75 + ds.ry, rx = 0.35 + Math.sin(t * 1.3) * 0.14 + ds.rx;
        if (fw === "pointer") { ry += SIG.px * 1.15; rx += -SIG.py * 0.65; }
        else if (fw === "scroll") { ry += SIG.scroll * Math.PI * 2; rx += SIG.scroll * 0.8; }
        const model = mat4Model(ry, rx, hasModal ? 1.15 : 1.0);
        const mvp = mat4Mul(mat4Persp(38, w / Math.max(1, h)), model);
        gl.uniformMatrix4fv(uM, false, model);
        gl.uniformMatrix4fv(uMVP, false, mvp);
        gl.uniform3fv(uCol, col);
        gl.uniform3f(uMat, mp[0], mp[1], mp[2]);
        const isLightTheme = (document.documentElement.getAttribute("data-maxel-theme") || document.documentElement.dataset.scDefaultTheme) === "light";
        gl.uniform1f(uAl, mp[3]);
        gl.uniform1f(uLi, isLightTheme ? 1.0 : 0.0);
        gl.bindVertexArray(mesh.vao);
        gl.drawArrays(gl.TRIANGLES, 0, mesh.count);
      }
      if (!anyVisible) { gl.disable(gl.SCISSOR_TEST); canvas.style.visibility = "hidden"; }
      else { canvas.style.visibility = "visible"; }
    };
    if (window.__MAXEL_TICK__) window.__MAXEL_TICK__(draw);
    else { const loop = (t) => { draw(t); requestAnimationFrame(loop); }; requestAnimationFrame(loop); }
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot); else boot();
})();
"##;

pub const SHADER_RUNTIME_JS: &str = r##"(() => {
  const SHADERS = [
__SHADERS__
  ];
  const hexRgb = (h) => {
    const s = String(h || "#38BDF8").replace("#", "");
    const f = s.length === 3 ? s.split("").map((c) => c + c).join("") : s;
    const n = parseInt(f, 16) || 0x38bdf8;
    return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
  };
  const VS = `#version 300 es
    in vec2 aPos; out vec2 vUv;
    void main() { vUv = aPos * 0.5 + 0.5; gl_Position = vec4(aPos, 0.0, 1.0); }`;
  const initShader = (cfg) => {
    const host = document.querySelector(`[data-sc-shader="${cfg.id}"]`);
    if (!host) return;
    const canvas = host.querySelector("canvas");
    if (!canvas) return;
    const gl = canvas.getContext("webgl2", { antialias: true, alpha: !!cfg.alpha, premultipliedAlpha: false });
    if (!gl) return;
    const FS = `#version 300 es
      precision highp float;
      in vec2 vUv;
      uniform float uTime; uniform float uScroll; uniform vec2 uMouse; uniform vec2 uResolution; uniform vec3 uColor;
      out vec4 frag;
      void main() {
        ${cfg.frag}
      }`;
    const comp = (t, s) => {
      const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh);
      if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) { console.warn("[Maxel Shader]", gl.getShaderInfoLog(sh)); gl.deleteShader(sh); return null; }
      return sh;
    };
    const v = comp(gl.VERTEX_SHADER, VS), f = comp(gl.FRAGMENT_SHADER, FS);
    if (!v || !f) return;
    const prog = gl.createProgram(); gl.attachShader(prog, v); gl.attachShader(prog, f); gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) { console.warn("[Maxel Shader link]", gl.getProgramInfoLog(prog)); return; }
    const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
    const buf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1, 1,-1, -1,1, -1,1, 1,-1, 1,1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const resize = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      const w = Math.max(2, Math.floor(host.clientWidth * dpr));
      const h = Math.max(2, Math.floor(host.clientHeight * dpr));
      if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
    };
    new ResizeObserver(resize).observe(host); resize();
    const uT = gl.getUniformLocation(prog, "uTime"), uS = gl.getUniformLocation(prog, "uScroll"), uMs = gl.getUniformLocation(prog, "uMouse"), uR = gl.getUniformLocation(prog, "uResolution"), uC = gl.getUniformLocation(prog, "uColor");
    let shVisible = { on: true };
    if ("IntersectionObserver" in window) {
      new IntersectionObserver((es) => { shVisible.on = es[0].isIntersecting; }, { rootMargin: "120px" }).observe(host);
    }
    const draw = (now) => {
      if (!shVisible.on || document.hidden) { return; }
      const api = window.__MAXEL__ || { state: {}, signals: { scroll: 0, px: 0, py: 0 } };
      const c = hexRgb(cfg.color(api.state, api.signals));
      gl.viewport(0, 0, canvas.width, canvas.height);
      if (cfg.alpha) { gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); }
      gl.useProgram(prog);
      gl.uniform1f(uT, (now * 0.001) * (cfg.speed || 1));
      gl.uniform1f(uS, api.signals.scroll || 0);
      gl.uniform2f(uMs, api.signals.px || 0, api.signals.py || 0);
      gl.uniform2f(uR, canvas.width, canvas.height);
      gl.uniform3f(uC, c[0], c[1], c[2]);
      gl.bindVertexArray(vao);
      gl.drawArrays(gl.TRIANGLES, 0, 6);
    };
    if (window.__MAXEL_TICK__) window.__MAXEL_TICK__(draw);
    else { const loop = (t) => { draw(t); requestAnimationFrame(loop); }; requestAnimationFrame(loop); }
  };
  const boot = () => SHADERS.forEach(initShader);
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot); else boot();
})();
"##;

pub const UI_RUNTIME_JS: &str = r##"window.__MAXEL_BOOT__ = (CFG) => {
  const S = CFG.state || {};
  const SIG = { scroll: 0, px: 0, py: 0 };
  const subs = [];
  const q = (id) => document.querySelector(`[data-sc-id="${id}"]`);
  const setText = (id, v) => { const e = q(id); if (e) e.textContent = v; };
  const setBg = (id, v) => { const e = q(id); if (e) e.style.backgroundColor = v; };
  const setColor = (id, v) => { const e = q(id); if (e) e.style.color = v; };
  const setShow = (id, v) => { const e = q(id); if (e) e.hidden = !Boolean(v); };
  const clickHandlers = Object.create(null);
  const on = (id, fn) => {
    clickHandlers[id] = fn;
    const e = q(id);
    if (e && !e.hasAttribute("data-sc-click-id")) e.addEventListener("click", fn);
  };
  document.addEventListener("click", (ev) => {
    const btn = ev.target && ev.target.closest ? ev.target.closest("[data-sc-click-id]") : null;
    if (!btn) return;
    const fn = clickHandlers[btn.getAttribute("data-sc-click-id")];
    if (fn) fn(ev);
  });
  const onSubmit = (id, cfg, onSub, onOk, onErr) => {
    const e = q(id);
    if (!e) return;
    e.addEventListener("submit", async (ev) => {
      ev.preventDefault();
      if (e.checkValidity && !e.checkValidity()) { e.reportValidity && e.reportValidity(); return; }
      const pfx = cfg.state || "";
      const trk = cfg.track || e.getAttribute("data-sc-track") || (cfg.action ? "form_submit" : "form_local");
      const btns = Array.from(e.querySelectorAll("button[type=submit],input[type=submit]"));
      const t0 = performance.now();
      if (pfx) { S[pfx + "_loading"] = true; S[pfx + "_error"] = ""; S[pfx + "_ok"] = false; S[pfx + "_status"] = 0; }
      btns.forEach((b) => { b.disabled = true; b.dataset.scBusy = "1"; });
      if (AN_CFG.forms) track("form_submit", { form: trk, method: cfg.method || "POST", action: cfg.action || "local" });
      update();
      onSub && onSub();
      try {
        if (cfg.action && !cfg.action.startsWith("mock:")) {
          const fd = new FormData(e);
          const isJson = cfg.format === "json";
          const hdrs = Object.assign({ "Accept": "application/json" }, cfg.headers || {});
          let body;
          if (isJson) {
            hdrs["Content-Type"] = "application/json";
            const obj = {};
            fd.forEach((v, k) => { obj[k] = v; });
            body = JSON.stringify(obj);
          } else {
            body = fd;
          }
          const res = await fetch(cfg.action, { method: cfg.method || "POST", body, headers: hdrs });
          const ms = Math.round(performance.now() - t0);
          if (pfx) { S[pfx + "_status"] = res.status; S[pfx + "_ms"] = ms; }
          if (AN_CFG.api) track("api_call", { name: trk, method: cfg.method || "POST", status: res.status, ms });
          if (!res.ok) throw new Error("HTTP " + res.status);
          if (pfx) { S[pfx + "_ok"] = true; }
          if (AN_CFG.forms) track("form_success", { form: trk, status: res.status, ms });
          if (cfg.reset) e.reset();
          onOk && onOk();
        } else {
          const ms = Math.round(performance.now() - t0);
          if (pfx) { S[pfx + "_status"] = 200; S[pfx + "_ok"] = true; S[pfx + "_ms"] = ms; }
          if (AN_CFG.forms) track("form_success", { form: trk, status: 200, ms, mock: true });
          if (cfg.reset) e.reset();
          onOk && onOk();
        }
      } catch (err) {
        const msg = String(err && err.message || err);
        if (pfx) { S[pfx + "_error"] = msg; S[pfx + "_ok"] = false; S[pfx + "_ms"] = Math.round(performance.now() - t0); }
        if (AN_CFG.forms) track("form_error", { form: trk, error: msg });
        onErr && onErr();
      } finally {
        if (pfx) S[pfx + "_loading"] = false;
        btns.forEach((b) => { b.disabled = false; delete b.dataset.scBusy; });
        update();
      }
    });
  };
  function updateSwatches() {
    document.querySelectorAll("[data-sc-sw-state]").forEach((el) => {
      const k = el.getAttribute("data-sc-sw-state");
      const i = Number(el.getAttribute("data-sc-sw-idx"));
      el.classList.toggle("active", Number(S[k]) === i);
    });
  }
  function bindInputs() {
    document.querySelectorAll("[data-sc-bind]").forEach((el) => {
      const k = el.getAttribute("data-sc-bind");
      if (S[k] !== undefined) el.value = String(S[k]);
      const ev = el.tagName === "SELECT" ? "change" : "input";
      el.addEventListener(ev, () => {
        S[k] = typeof S[k] === "number" ? (el.value === "" ? 0 : Number(el.value)) : el.value;
        if (el.hasAttribute("data-sc-depth-slider")) {
          document.documentElement.style.setProperty("--sc-depth", String(Math.max(0, Math.min(2, Number(el.value) || 0))));
        }
        update();
      });
    });
    document.querySelectorAll("[data-sc-bind-bool]").forEach((el) => {
      const k = el.getAttribute("data-sc-bind-bool");
      if (S[k] !== undefined) el.checked = Boolean(S[k]);
      el.addEventListener("change", () => { S[k] = Boolean(el.checked); update(); });
    });
  }
  const enterEls = Array.from(document.querySelectorAll("[data-sc-enter]"));
  if (enterEls.length) {
    const triggerEnter = (el) => {
      if (el.classList.contains("sc-in")) return;
      el.classList.add("sc-in");
      const delay = parseFloat(getComputedStyle(el).getPropertyValue("--sc-delay")) || 0;
      const done = () => el.classList.add("sc-entered");
      el.addEventListener("animationend", done, { once: true });
      setTimeout(done, delay + 950);
    };
    if (typeof IntersectionObserver !== "undefined") {
      const io = new IntersectionObserver((entries) => {
        for (const en of entries) {
          if (en.isIntersecting) { triggerEnter(en.target); io.unobserve(en.target); }
        }
      }, { threshold: 0.06 });
      enterEls.forEach((el) => io.observe(el));
    } else {
      enterEls.forEach(triggerEnter);
    }
  }
  const els3d = Array.from(document.querySelectorAll("[data-sc-3d]"));
  const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const attachLocalTilt = (el, maxTilt) => {
    el.addEventListener("pointermove", (e) => {
      const r = el.getBoundingClientRect();
      if (r.width < 2 || r.height < 2) return;
      const nx = ((e.clientX - r.left) / r.width) * 2 - 1;
      const ny = ((e.clientY - r.top) / r.height) * 2 - 1;
      el.style.setProperty("--lrx", (-ny * maxTilt).toFixed(2) + "deg");
      el.style.setProperty("--lry", (nx * maxTilt).toFixed(2) + "deg");
      el.style.setProperty("--lgx", ((nx * 0.5 + 0.5) * 100).toFixed(1) + "%");
      el.style.setProperty("--lgy", ((ny * 0.5 + 0.5) * 100).toFixed(1) + "%");
      el.style.setProperty("--lgop", "1");
    });
    el.addEventListener("pointerleave", () => {
      el.style.setProperty("--lrx", "0deg");
      el.style.setProperty("--lry", "0deg");
      el.style.setProperty("--lgop", "0");
    });
  };
  if (!reduced) {
    document.querySelectorAll("[data-sc-3d=\"card\"]").forEach((el) => attachLocalTilt(el, Number(el.getAttribute("data-sc-tilt")) || 11));
    document.querySelectorAll("[data-sc-cell=\"1\"]").forEach((el) => attachLocalTilt(el, 12));
    document.querySelectorAll("[data-sc-depth-img=\"1\"]").forEach((el) => attachLocalTilt(el, 10));
  }
  // Fullscreen / near-window Focus Expand viewer for 3D cards (click ⤢ or double-click card)
  const openExpand = (card) => {
    const old = document.querySelector(".sc-expand-ov");
    if (old) old.remove();
    const ov = document.createElement("div");
    ov.className = "sc-expand-ov";
    const clone = card.cloneNode(true);
    clone.querySelectorAll(".sc-exp-btn").forEach((b) => b.remove());
    clone.classList.add("sc-expanded-card");
    const close = document.createElement("button");
    close.type = "button";
    close.className = "sc-exp-close";
    close.textContent = "×";
    close.setAttribute("aria-label", "Close");
    const dismiss = () => { ov.classList.remove("open"); setTimeout(() => ov.remove(), 220); };
    close.onclick = dismiss;
    ov.addEventListener("click", (e) => { if (e.target === ov) dismiss(); });
    const onKey = (e) => { if (e.key === "Escape") { dismiss(); window.removeEventListener("keydown", onKey); } };
    window.addEventListener("keydown", onKey);
    // Sync action buttons inside expanded modal back to original card buttons
    const origBtns = Array.from(card.querySelectorAll("button:not(.sc-exp-btn)"));
    Array.from(clone.querySelectorAll("button")).forEach((b, i) => {
      if (origBtns[i]) b.addEventListener("click", () => origBtns[i].click());
    });
    clone.appendChild(close);
    ov.appendChild(clone);
    document.body.appendChild(ov);
    attachLocalTilt(clone, 6);
    requestAnimationFrame(() => ov.classList.add("open"));
  };
  document.querySelectorAll("[data-sc-expandable=\"1\"]").forEach((card) => {
    const btn = card.querySelector("[data-sc-expand=\"1\"]");
    if (btn) btn.addEventListener("click", (e) => { e.stopPropagation(); openExpand(card); });
    card.addEventListener("dblclick", () => openExpand(card));
  });
  if (els3d.length && !reduced) {
    const st3d = els3d.filter((el) => el.getAttribute("data-sc-3d") !== "card").map((el) => ({ el, rx: 4, ry: -4, tilt: Number(el.getAttribute("data-sc-tilt")) || 10, kind: el.getAttribute("data-sc-3d") }));
    const tick3d = () => {
      const d = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--sc-depth"));
      const dm = Number.isFinite(d) ? d : 1;
      for (const item of st3d) {
        const tx = (item.kind === "text" ? (-SIG.py * item.tilt + 6) : (-SIG.py * item.tilt + 4)) * dm;
        const ty = SIG.px * item.tilt * dm;
        item.rx += (tx - item.rx) * 0.12;
        item.ry += (ty - item.ry) * 0.12;
        item.el.style.setProperty("--rx", item.rx.toFixed(2) + "deg");
        item.el.style.setProperty("--ry", item.ry.toFixed(2) + "deg");
        item.el.style.setProperty("--gx", ((SIG.px * 0.5 + 0.5) * 100).toFixed(1) + "%");
        item.el.style.setProperty("--gy", ((SIG.py * 0.5 + 0.5) * 100).toFixed(1) + "%");
      }
      requestAnimationFrame(tick3d);
    };
    requestAnimationFrame(tick3d);
  }
  if (S.depth !== undefined && typeof S.depth === "number") {
    document.documentElement.style.setProperty("--sc-depth", String(S.depth));
  }
  const PERSIST = CFG.persist || [];
  const persistKey = (k) => "maxel:site:" + k;
  if (PERSIST.length) {
    try {
      for (const k of PERSIST) {
        const raw = localStorage.getItem(persistKey(k));
        if (raw !== null) S[k] = JSON.parse(raw);
      }
    } catch (_) {}
  }
  const savePersist = () => {
    if (!PERSIST.length) return;
    try {
      for (const k of PERSIST) localStorage.setItem(persistKey(k), JSON.stringify(S[k]));
    } catch (_) {}
  };
  const FOR_SOURCES = CFG.forSources || [];
  const FETCHES = CFG.fetches || {};
  const APIS = CFG.apis || {};
  const renderFor = (name) => {
    const raw = Array.isArray(S[name]) ? S[name] : [];
    document.querySelectorAll(`[data-sc-for="${name}"]`).forEach((host) => {
      const tpl = host.querySelector("template");
      if (!tpl) return;
      let items = raw.slice();
      const sKey = host.getAttribute("data-sc-search");
      if (sKey && S[sKey]) {
        const q = String(S[sKey]).trim().toLowerCase();
        if (q) items = items.filter((it) => Object.values(it || {}).some((v) => String(v ?? "").toLowerCase().includes(q)));
      }
      const oKey = host.getAttribute("data-sc-sort");
      if (oKey && S[oKey]) {
        const spec = String(S[oKey]).trim();
        const desc = spec.startsWith("-");
        const fld = desc ? spec.slice(1) : spec;
        if (fld) items.sort((a, b) => {
          const va = a && a[fld] !== undefined ? a[fld] : "";
          const vb = b && b[fld] !== undefined ? b[fld] : "";
          const na = Number(va), nb = Number(vb);
          const cmp = Number.isFinite(na) && Number.isFinite(nb) && va !== "" && vb !== "" ? na - nb : String(va).localeCompare(String(vb));
          return desc ? -cmp : cmp;
        });
      }
      Array.from(host.children).forEach((ch) => { if (ch.tagName !== "TEMPLATE") ch.remove(); });
      if (S[name + "_loading"]) {
        for (let i = 0; i < 2; i++) {
          const sk = document.createElement("div");
          sk.className = "sc-for-skel";
          host.appendChild(sk);
        }
        return;
      }
      if (!items.length) {
        const emptyMsg = host.getAttribute("data-sc-empty");
        if (emptyMsg) {
          const em = document.createElement("div");
          em.className = "sc-for-empty";
          em.textContent = emptyMsg;
          host.appendChild(em);
        }
        return;
      }
      for (const item of items) {
        const frag = tpl.content.cloneNode(true);
        frag.querySelectorAll("[data-sc-item-field]").forEach((el) => {
          const field = el.getAttribute("data-sc-item-field");
          const val = field === "." ? item : field.split(".").reduce((o, p) => (o && o[p] !== undefined ? o[p] : ""), item);
          el.textContent = val === null || val === undefined ? "" : String(val);
        });
        host.appendChild(frag);
      }
    });
  };
  const filterTables = () => {
    document.querySelectorAll("[data-sc-table-search]").forEach((wrap) => {
      const k = wrap.getAttribute("data-sc-table-search");
      const q = String(S[k] ?? "").trim().toLowerCase();
      wrap.querySelectorAll("tbody tr").forEach((tr) => {
        tr.hidden = Boolean(q && !tr.textContent.toLowerCase().includes(q));
      });
    });
  };
  document.querySelectorAll("[data-sc-table-sort]").forEach((wrap) => {
    const ths = Array.from(wrap.querySelectorAll("th[data-sc-sort-col]"));
    const tbody = wrap.querySelector("tbody");
    if (!tbody) return;
    ths.forEach((th) => th.addEventListener("click", () => {
      const idx = Number(th.getAttribute("data-sc-sort-col"));
      const cur = th.getAttribute("aria-sort");
      const next = cur === "ascending" ? "descending" : "ascending";
      ths.forEach((x) => { x.setAttribute("aria-sort", "none"); const ind = x.querySelector(".sc-sort-ind"); if (ind) ind.textContent = "↕"; });
      th.setAttribute("aria-sort", next);
      const ind = th.querySelector(".sc-sort-ind"); if (ind) ind.textContent = next === "ascending" ? "▲" : "▼";
      const rows = Array.from(tbody.querySelectorAll("tr"));
      rows.sort((a, b) => {
        const ta = (a.children[idx]?.textContent || "").trim();
        const tb = (b.children[idx]?.textContent || "").trim();
        const na = Number(ta.replace(/[^0-9.-]/g, "")), nb = Number(tb.replace(/[^0-9.-]/g, ""));
        const c = ta !== "" && tb !== "" && Number.isFinite(na) && Number.isFinite(nb) && /[0-9]/.test(ta) && /[0-9]/.test(tb) ? na - nb : ta.localeCompare(tb);
        return next === "ascending" ? c : -c;
      });
      rows.forEach((r) => tbody.appendChild(r));
      track("table_sort", { col: idx, dir: next });
    }));
  });
  const buildUrl = (url, query) => {
    if (!query || !Object.keys(query).length) return url;
    const sep = url.includes("?") ? "&" : "?";
    return url + sep + new URLSearchParams(query).toString();
  };
  const fetchWithTimeout = async (url, opts, timeoutMs) => {
    const ac = typeof AbortController !== "undefined" ? new AbortController() : null;
    const t = ac && timeoutMs > 0 ? setTimeout(() => ac.abort(), timeoutMs) : null;
    try {
      return await fetch(url, ac ? Object.assign({}, opts, { signal: ac.signal }) : opts);
    } finally { if (t) clearTimeout(t); }
  };
  const reloadFetch = async (name) => {
    const cfg = FETCHES[name];
    if (!cfg) return;
    const fullUrl = buildUrl(cfg.url, cfg.query);
    if (cfg.cache) {
      try {
        const cached = sessionStorage.getItem("maxel:cache:" + fullUrl);
        if (cached) {
          S[name] = JSON.parse(cached); S[name + "_loading"] = false; S[name + "_status"] = 200;
          renderFor(name); update(); return S[name];
        }
      } catch (_) {}
    }
    S[name + "_loading"] = true; S[name + "_error"] = "";
    const t0 = performance.now();
    try {
      const res = await fetchWithTimeout(fullUrl, { method: cfg.method || "GET", headers: cfg.headers || {} }, cfg.timeout || 10000);
      const ms = Math.round(performance.now() - t0);
      S[name + "_status"] = res.status; S[name + "_ms"] = ms;
      if (AN_CFG.api) track("api_call", { name, method: cfg.method || "GET", status: res.status, ms });
      if (!res.ok) throw new Error("HTTP " + res.status);
      let data = await res.json();
      if (Array.isArray(data) && cfg.limit > 0) data = data.slice(0, cfg.limit);
      S[name] = Array.isArray(data) ? data : [data];
      if (cfg.cache) { try { sessionStorage.setItem("maxel:cache:" + fullUrl, JSON.stringify(S[name])); } catch (_) {} }
      return S[name];
    } catch (err) {
      S[name + "_error"] = String(err && err.message || err);
      S[name + "_ms"] = Math.round(performance.now() - t0);
      if (AN_CFG.api) track("api_error", { name, error: S[name + "_error"] });
    } finally {
      S[name + "_loading"] = false;
      renderFor(name);
      update();
    }
  };
  const callApi = async (name, payload, extraOpts) => {
    const cfg = APIS[name];
    if (!cfg) return null;
    S[name + "_loading"] = true; S[name + "_error"] = ""; S[name + "_ok"] = false;
    const t0 = performance.now();
    const tries = (cfg.retries || 0) + 1;
    let lastErr = null;
    for (let i = 0; i < tries; i++) {
      try {
        const headers = Object.assign({ "Accept": "application/json" }, cfg.headers || {}, (extraOpts && extraOpts.headers) || {});
        const method = (extraOpts && extraOpts.method) || cfg.method || "POST";
        const opts = { method, headers };
        if (payload !== undefined && method !== "GET" && method !== "HEAD") {
          headers["Content-Type"] = headers["Content-Type"] || "application/json";
          opts.body = typeof payload === "string" ? payload : JSON.stringify(payload);
        }
        const res = await fetchWithTimeout(cfg.url, opts, cfg.timeout || 10000);
        const ms = Math.round(performance.now() - t0);
        const txt = await res.text();
        S[name + "_status"] = res.status; S[name + "_ms"] = ms; S[name + "_data"] = txt.slice(0, 400); S[name + "_ok"] = res.ok;
        if (AN_CFG.api) track("api_call", { name, method, status: res.status, ms });
        if (!res.ok) throw new Error("HTTP " + res.status);
        S[name + "_loading"] = false; update();
        try { return JSON.parse(txt); } catch (_) { return txt; }
      } catch (err) { lastErr = err; }
    }
    S[name + "_error"] = String(lastErr && lastErr.message || lastErr);
    S[name + "_ms"] = Math.round(performance.now() - t0);
    S[name + "_loading"] = false;
    if (AN_CFG.api) track("api_error", { name, error: S[name + "_error"] });
    update();
    return null;
  };
  const apiHelper = {
    call: callApi,
    reload: reloadFetch,
    get: (u, o) => fetchWithTimeout(u, Object.assign({ method: "GET" }, o), (o && o.timeout) || 10000).then((r) => r.json()),
    post: (u, d, o) => fetchWithTimeout(u, Object.assign({ method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(d) }, o), (o && o.timeout) || 10000).then((r) => r.json()),
    put: (u, d, o) => fetchWithTimeout(u, Object.assign({ method: "PUT", headers: { "Content-Type": "application/json" }, body: JSON.stringify(d) }, o), (o && o.timeout) || 10000).then((r) => r.json()),
    patch: (u, d, o) => fetchWithTimeout(u, Object.assign({ method: "PATCH", headers: { "Content-Type": "application/json" }, body: JSON.stringify(d) }, o), (o && o.timeout) || 10000).then((r) => r.json()),
    delete: (u, o) => fetchWithTimeout(u, Object.assign({ method: "DELETE" }, o), (o && o.timeout) || 10000).then((r) => r.json()),
  };
  const dialogClosers = Object.create(null);
  const onModalClose = (id, fn) => {
    const ov = q(id);
    if (!ov) return;
    const closeFn = () => {
      const kind = ov.getAttribute("data-sc-dialog") || "modal";
      track(kind + "_close", { label: ov.getAttribute("data-sc-label") || "" });
      fn();
    };
    dialogClosers[id] = closeFn;
    ov.querySelectorAll(`[data-sc-modal-close="${id}"]`).forEach((b) => b.addEventListener("click", closeFn));
    ov.addEventListener("click", (e) => { if (e.target === ov) closeFn(); });
  };
  window.addEventListener("keydown", (e) => {
    if (e.key !== "Escape") return;
    const anOv = document.getElementById("maxel-an-ov");
    if (anOv) { anOv.remove(); return; }
    const open = Array.from(document.querySelectorAll("[data-sc-dialog]")).filter((d) => !d.hidden);
    if (!open.length) return;
    const top = open[open.length - 1];
    const cid = top.getAttribute("data-sc-id");
    if (cid && dialogClosers[cid]) dialogClosers[cid]();
  });
  document.querySelectorAll("[data-sc-tabs]").forEach((wrap) => {
    const btns = Array.from(wrap.querySelectorAll("[data-sc-tab-idx]"));
    const panels = Array.from(wrap.querySelectorAll("[data-sc-panel-idx]"));
    btns.forEach((b) => b.addEventListener("click", () => {
      const idx = b.getAttribute("data-sc-tab-idx");
      btns.forEach((x) => x.setAttribute("aria-selected", x === b ? "true" : "false"));
      panels.forEach((p) => p.hidden = p.getAttribute("data-sc-panel-idx") !== idx);
      track("tab_change", { tab: (b.textContent || "").trim(), idx: Number(idx) });
    }));
  });
  function update() {
    if (CFG.bindings) CFG.bindings({ setText, setBg, setColor, setShow }, S, SIG);
    for (const src of FOR_SOURCES) renderFor(src);
    filterTables();
    updateSwatches();
    savePersist();
    for (const fn of subs) fn(S, SIG);
  }
  const SMOOTH_SCROLL = !!CFG.smooth;
  SIG.sections = {};
  let targetScrollY = window.scrollY, curScrollY = window.scrollY, smoothRaf = 0, smoothLast = 0;
  // Cache layout geometry (offsetTop / offsetHeight) — invalidated only on resize/load (zero getBoundingClientRect per scroll tick!)
  let pinCache = [], secCache = [], revealCache = [], cachedMaxScroll = 1;
  const rebuildScrollCache = () => {
    const docY = window.scrollY;
    cachedMaxScroll = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
    pinCache = Array.from(document.querySelectorAll("[data-sc-pin]")).map((el) => {
      const r = el.getBoundingClientRect();
      const track = el.querySelector("[data-sc-horiz]");
      const maxShift = track ? Math.max(0, track.scrollWidth - el.clientWidth + 48) : 0;
      const revEls = Array.from(el.querySelectorAll("[data-sc-reveal-at]")).map((ch) => ({ el: ch, at: parseFloat(ch.getAttribute("data-sc-reveal-at") || "0") }));
      return { el, id: el.id, top: r.top + docY, height: r.height, track, maxShift, revEls, lastP: -1 };
    });
    secCache = Array.from(document.querySelectorAll("section[id], [data-sc-pin=\"1\"][id]")).map((el) => {
      const r = el.getBoundingClientRect();
      return { id: el.id, top: r.top + docY, height: r.height, hdrTheme: el.getAttribute("data-sc-hdr-theme") || "" };
    });
    revealCache = Array.from(document.querySelectorAll("[data-sc-reveal]")).map((el) => {
      const r = el.getBoundingClientRect();
      return { el, top: r.top + docY };
    });
  };
  const updatePinSections = () => {
    const sy = window.scrollY;
    const vh = Math.max(1, window.innerHeight);
    for (const c of pinCache) {
      const span = Math.max(1, c.height - vh);
      const p = Math.min(1, Math.max(0, (sy - c.top) / span));
      if (Math.abs(p - c.lastP) > 0.0005) {
        c.lastP = p;
        c.el.style.setProperty("--sc-pin-p", p.toFixed(4));
        if (c.track) c.track.style.transform = `translate3d(${(-p * c.maxShift).toFixed(1)}px,0,0)`;
        if (c.revEls && c.revEls.length) {
          for (const rv of c.revEls) {
            if (p >= rv.at) rv.el.classList.add("sc-pin-on");
            else rv.el.classList.remove("sc-pin-on");
          }
        }
      }
      if (c.id) SIG.sections[c.id] = p;
    }
    for (const s of secCache) {
      // Above-the-fold sections (like hero at top=0) use exit-progress so scrollY=0 starts cleanly at 0.0!
      if (s.top < vh * 0.95) {
        SIG.sections[s.id] = Math.min(1, Math.max(0, (sy - s.top) / Math.max(1, s.height)));
      } else {
        SIG.sections[s.id] = Math.min(1, Math.max(0, (vh + sy - s.top) / Math.max(1, vh + s.height)));
      }
    }
  };
  const checkReveals = () => {
    const limit = window.scrollY + (window.innerHeight || 800) * 1.15;
    for (const item of revealCache) {
      if (item.el.classList.contains("sc-revealed")) continue;
      if (item.top < limit) item.el.classList.add("sc-revealed");
    }
  };
  const updateHeaderTheme = () => {
    const hdr = document.querySelector("header");
    let active = "";
    const vh = Math.max(1, window.innerHeight);
    const probeY = window.scrollY + (hdr ? Math.min(80, hdr.offsetHeight || 64) : 64);
    const midY = window.scrollY + vh * 0.42;
    let activeIdx = 0;
    let activeSecId = "";
    for (let i = 0; i < secCache.length; i++) {
      const s = secCache[i];
      if (s.hdrTheme && probeY >= s.top && probeY < s.top + s.height) active = s.hdrTheme;
      if (midY >= s.top) { activeIdx = i; activeSecId = s.id; }
    }
    if (hdr) {
      if (active) hdr.setAttribute("data-hdr-theme", active);
      else hdr.removeAttribute("data-hdr-theme");
      if (activeSecId) {
        hdr.setAttribute("data-active-sec", activeSecId);
        hdr.setAttribute("data-active-idx", String(activeIdx + 1).padStart(2, "0"));
      }
    }
    if (activeSecId) document.body.setAttribute("data-active-sec", activeSecId);
    const total = Math.max(1, secCache.length);
    const chapText = `${String(activeIdx + 1).padStart(2, "0")} / ${String(total).padStart(2, "0")}`;
    document.querySelectorAll("[data-sc-chapter]").forEach((el) => { el.textContent = chapText; });
    if (activeSecId) {
      document.querySelectorAll("header a[href^=\"#\"], nav a[href^=\"#\"]").forEach((a) => {
        const match = a.getAttribute("href") === `#${activeSecId}`;
        a.classList.toggle("is-active", match);
        if (match) a.setAttribute("aria-current", "true");
        else a.removeAttribute("aria-current");
      });
    }
  };
  let scrollDirty = false;
  const runScrollWork = () => {
    scrollDirty = false;
    SIG.scroll = Math.min(1, Math.max(0, window.scrollY / cachedMaxScroll));
    if (revealCache.length) checkReveals();
    updatePinSections();
    updateHeaderTheme();
    if (typeof window.__MAXEL_SCROLL_CB__ === "function") window.__MAXEL_SCROLL_CB__();
  };
  const onScroll = () => {
    if (SMOOTH_SCROLL && !smoothRaf) { curScrollY = window.scrollY; targetScrollY = window.scrollY; }
    if (!scrollDirty) { scrollDirty = true; requestAnimationFrame(runScrollWork); }
  };
  const onResize = () => { rebuildScrollCache(); onScroll(); };
  const inIframe = (() => { try { return window.self !== window.top; } catch (_) { return true; } })();
  if (SMOOTH_SCROLL && !inIframe && !reduced && !("ontouchstart" in window)) {
    window.addEventListener("wheel", (e) => {
      if (e.ctrlKey || e.target.closest("[data-sc-no-smooth]")) return;
      const max = Math.max(0, cachedMaxScroll);
      if (max <= 0) return;
      e.preventDefault();
      targetScrollY = Math.max(0, Math.min(max, targetScrollY + e.deltaY));
      if (!smoothRaf) {
        smoothLast = performance.now();
        const step = (now) => {
          const dt = Math.min(0.05, Math.max(0.001, (now - smoothLast) / 1000));
          smoothLast = now;
          const diff = targetScrollY - curScrollY;
          if (Math.abs(diff) < 0.5) {
            curScrollY = targetScrollY;
            window.scrollTo(0, curScrollY);
            smoothRaf = 0;
            return;
          }
          // Frame-rate independent exponential damping (identical feel on 60/120/144 Hz!)
          curScrollY += diff * (1 - Math.exp(-10.5 * dt));
          window.scrollTo(0, curScrollY);
          smoothRaf = requestAnimationFrame(step);
        };
        smoothRaf = requestAnimationFrame(step);
      }
    }, { passive: false });
  }
  rebuildScrollCache();
  window.addEventListener("load", onResize, { once: true });
  if (revealCache.length) requestAnimationFrame(checkReveals);
  window.addEventListener("scroll", onScroll, { passive: true });
  window.addEventListener("resize", onResize, { passive: true });
  window.addEventListener("pointermove", (e) => {
    SIG.px = (e.clientX / Math.max(1, window.innerWidth)) * 2 - 1;
    SIG.py = (e.clientY / Math.max(1, window.innerHeight)) * 2 - 1;
  }, { passive: true });
  onScroll();
  bindInputs();
  if (CFG.handlers) CFG.handlers({ on, apiHelper, reloadFetch }, S, SIG, update, track);
  if (CFG.submits) CFG.submits({ onSubmit }, S, SIG, update);
  if (CFG.closes) CFG.closes({ onModalClose }, S, SIG, update);
  if (CFG.fetchesInit) CFG.fetchesInit({ reloadFetch }, S, SIG, update);
  const MOTIONS = CFG.motions || [];
  const motionTargets = {};
  const hasExplode = MOTIONS.some((m) => (m.frames || []).some((f) => f.p && f.p.explode > 0));
  const motionState = MOTIONS.map((m) => ({ m, t: 0, dir: 1, playing: m.trigger === "timer" || m.trigger === "auto", last: performance.now() }));
  const ease = (x) => (x < 0.5 ? 4*x*x*x : 1 - Math.pow(-2*x + 2, 3) / 2);
  const sampleMotion = (m, t) => {
    const fs = m.frames;
    if (!fs || !fs.length) return {};
    if (fs.length === 1 || t <= fs[0].t) return fs[0].p;
    if (t >= fs[fs.length - 1].t) return fs[fs.length - 1].p;
    for (let i = 0; i < fs.length - 1; i++) {
      const a = fs[i], b = fs[i + 1];
      if (t >= a.t && t <= b.t) {
        const u = ease((t - a.t) / Math.max(0.0001, b.t - a.t));
        const out = {};
        const keys = new Set([...Object.keys(a.p), ...Object.keys(b.p)]);
        for (const k of keys) {
          const va = a.p[k] ?? 0, vb = b.p[k] ?? va;
          out[k] = va + (vb - va) * u;
        }
        return out;
      }
    }
    return fs[fs.length - 1].p;
  };
  const domTargetCache = new Map();
  const resolveDomTargets = (name) => {
    if (domTargetCache.has(name)) return domTargetCache.get(name);
    let found = [];
    const r = document.querySelectorAll(`[data-sc-ref="${name}"]`);
    if (r.length) found = Array.from(r);
    else {
      const byId = document.getElementById(name);
      if (byId) found = [byId];
      else {
        try { const byTag = document.querySelectorAll(name); if (byTag.length) found = Array.from(byTag); } catch (_) {}
      }
    }
    domTargetCache.set(name, found);
    return found;
  };
  const motionApi = {
    targets: motionTargets,
    hasExplode,
    list: () => MOTIONS.map((m) => m.name),
    play: (name) => { for (const s of motionState) if (s.m.name === name) { s.playing = true; s.last = performance.now(); if (s.t >= 1) s.t = 0; } },
    pause: (name) => { for (const s of motionState) if (s.m.name === name) s.playing = false; },
    reset: (name) => { for (const s of motionState) if (s.m.name === name) { s.t = 0; s.dir = 1; s.playing = false; } },
    setTrigger: (name, trig) => { for (const s of motionState) if (s.m.name === name) { s.m.trigger = trig; s.playing = (trig === "timer" || trig === "auto"); s.last = performance.now(); } },
  };
  // Unified requestAnimationFrame ticker shared across motion, stage.js, mini3d.js, and shader.js
  const tickSubs = [];
  let tickRaf = 0;
  const runTick = (now) => {
    tickRaf = 0;
    for (let i = 0; i < tickSubs.length; i++) {
      try { tickSubs[i](now); } catch (_) {}
    }
    if (tickSubs.length) tickRaf = requestAnimationFrame(runTick);
  };
  window.__MAXEL_TICK__ = (fn) => {
    if (typeof fn !== "function") return;
    if (!tickSubs.includes(fn)) tickSubs.push(fn);
    if (!tickRaf) tickRaf = requestAnimationFrame(runTick);
  };
  if (motionState.length && !reduced) {
    const tickMotions = (now) => {
      // Group motions by target so multiple scroll("section") timelines compose cleanly without overwriting!
      const perTarget = new Map();
      for (const s of motionState) {
        const dt = Math.min(0.08, Math.max(0, (now - s.last) / 1000));
        s.last = now;
        if (s.m.trigger === "scroll") {
          if (s.m.scrollSection && SIG.sections && SIG.sections[s.m.scrollSection] !== undefined) {
            s.t = SIG.sections[s.m.scrollSection];
          } else {
            s.t = SIG.scroll;
          }
        } else if (s.m.trigger === "pointer") {
          s.t = Math.max(0, Math.min(1, SIG.px * 0.5 + 0.5));
        } else if (s.playing) {
          s.t += (dt * 1000 / Math.max(100, s.m.duration)) * s.dir;
          if (s.t >= 1) {
            if (s.m.pingpong) { s.t = 1; s.dir = -1; }
            else if (s.m.loop) { s.t = 0; }
            else { s.t = 1; s.playing = false; }
          } else if (s.t <= 0) {
            s.t = 0; s.dir = 1;
            if (!s.m.loop) s.playing = false;
          }
        }
        let arr = perTarget.get(s.m.target);
        if (!arr) { arr = []; perTarget.set(s.m.target, arr); }
        arr.push(s);
      }
      for (const [targetName, list] of perTarget.entries()) {
        let vals;
        if (list.length === 1) {
          vals = sampleMotion(list[0].m, list[0].t);
        } else {
          // Priority: 1) active scroll section (0 < t < 1), 2) playing non-scroll, 3) smooth gap blend between neighboring scroll chapters!
          const activeScroll = list.filter((x) => x.m.trigger === "scroll" && x.t > 0.001 && x.t < 0.999);
          const playingOther = list.filter((x) => x.m.trigger !== "scroll" && (x.playing || x.m.trigger === "pointer"));
          if (activeScroll.length) {
            let chosen = activeScroll[0];
            if (activeScroll.length > 1) {
              const vh = Math.max(1, window.innerHeight);
              const mid = window.scrollY + vh * 0.5;
              let bestD = Infinity;
              for (const cand of activeScroll) {
                const sc = secCache.find((q) => q.id === cand.m.scrollSection);
                if (!sc) continue;
                const d = (mid >= sc.top && mid <= sc.top + sc.height) ? 0 : Math.abs((sc.top + sc.height * 0.5) - mid);
                if (d < bestD) { bestD = d; chosen = cand; }
              }
            }
            vals = sampleMotion(chosen.m, chosen.t);
          } else if (playingOther.length) {
            const chosen = playingOther[playingOther.length - 1];
            vals = sampleMotion(chosen.m, chosen.t);
          } else {
            const scrollList = list.filter((x) => x.m.trigger === "scroll" && x.m.scrollSection);
            let prev = null, next = null;
            for (const x of scrollList) {
              if (x.t >= 0.999) prev = x;
              else if (!next && x.t <= 0.001) next = x;
            }
            if (prev && next) {
              const sp = secCache.find((sc) => sc.id === prev.m.scrollSection);
              const sn = secCache.find((sc) => sc.id === next.m.scrollSection);
              const vh = Math.max(1, window.innerHeight);
              if (sp && sn && sn.top > sp.top) {
                const startY = sp.top + sp.height * (sp.top < vh * 0.95 ? 1.0 : 0.75);
                const endY = Math.max(startY + 1, sn.top - vh * 0.5);
                const u = Math.min(1, Math.max(0, (window.scrollY - startY) / (endY - startY)));
                const gapBlend = u * u * (3 - 2 * u);
                const vp = sampleMotion(prev.m, 1);
                const vn = sampleMotion(next.m, 0);
                vals = { ...vp };
                for (const k of Object.keys(vn)) {
                  if (typeof vn[k] === "number" && typeof vp[k] === "number") vals[k] = vp[k] + (vn[k] - vp[k]) * gapBlend;
                  else if (vals[k] === undefined) vals[k] = vn[k];
                }
              } else {
                vals = sampleMotion(prev.m, 1);
              }
            } else if (prev) {
              vals = sampleMotion(prev.m, 1);
            } else {
              vals = sampleMotion(list[0].m, list[0].t);
            }
          }
        }
        motionTargets[targetName] = vals;
        const els = resolveDomTargets(targetName);
        for (const el of els) {
          const tx = vals.x || 0, ty = vals.y || 0;
          el.style.translate = `${tx.toFixed(1)}px ${ty.toFixed(1)}px`;
          if (vals.scale !== undefined) el.style.scale = String(vals.scale.toFixed(3));
          if (vals.rotZ !== undefined) el.style.rotate = `${vals.rotZ.toFixed(2)}deg`;
          if (vals.opacity !== undefined) el.style.opacity = String(vals.opacity.toFixed(3));
        }
      }
    };
    window.__MAXEL_TICK__(tickMotions);
  }
  // Optional lightweight magnetic ring cursor (meta { cursor: true }, auto-off on touch / reduced-motion)
  if (CFG.cursor && !reduced && !("ontouchstart" in window)) {
    const cur = document.createElement("div");
    cur.className = "sc-cursor";
    document.body.appendChild(cur);
    let cx = -100, cy = -100, tx = -100, ty = -100, hov = false;
    window.addEventListener("pointermove", (e) => { tx = e.clientX; ty = e.clientY; hov = !!e.target.closest("a,button,[role=tab],input,select"); }, { passive: true });
    const tickCur = () => {
      cx += (tx - cx) * 0.22; cy += (ty - cy) * 0.22;
      cur.style.transform = `translate3d(${(cx - 14).toFixed(1)}px,${(cy - 14).toFixed(1)}px,0) scale(${hov ? 1.55 : 1})`;
      requestAnimationFrame(tickCur);
    };
    requestAnimationFrame(tickCur);
  }
  // Sync accordion aria-expanded for screen readers & automated checks
  document.querySelectorAll("details.sc-acc").forEach((det) => {
    const sum = det.querySelector("summary");
    if (!sum) return;
    sum.setAttribute("aria-expanded", det.open ? "true" : "false");
    det.addEventListener("toggle", () => sum.setAttribute("aria-expanded", det.open ? "true" : "false"));
  });
  // Built-in first-party Analytics & Telemetry (0 cookies, 0 GTM, optional beacon endpoint + live inspector)
  const AN_CFG = CFG.analytics || { enabled: false };
  const AN_KEY = "maxel:analytics:v1";
  const dntOn = AN_CFG.respectDnt && (navigator.doNotTrack === "1" || navigator.globalPrivacyControl === true);
  const anStore = (() => {
    if (!AN_CFG.storage || dntOn) return { pageviews: 0, errors: 0, maxScroll: 0, vitals: {}, counts: {}, apiMs: [], events: [] };
    try {
      const raw = JSON.parse(localStorage.getItem(AN_KEY) || "null");
      if (raw && typeof raw === "object") return Object.assign({ pageviews: 0, errors: 0, maxScroll: 0, vitals: {}, counts: {}, apiMs: [], events: [] }, raw);
    } catch (_) {}
    return { pageviews: 0, errors: 0, maxScroll: 0, vitals: {}, counts: {}, apiMs: [], events: [] };
  })();
  const analyticsEvents = anStore.events;
  const saveAn = () => { if (AN_CFG.storage && !dntOn) { try { localStorage.setItem(AN_KEY, JSON.stringify(anStore)); } catch (_) {} } };
  const sendBeaconEv = (ev) => {
    if (!AN_CFG.endpoint || dntOn) return;
    const payload = JSON.stringify(ev);
    try {
      if (navigator.sendBeacon) {
        const ok = navigator.sendBeacon(AN_CFG.endpoint, new Blob([payload], { type: "application/json" }));
        if (ok) return;
      }
      fetch(AN_CFG.endpoint, { method: "POST", body: payload, headers: { "Content-Type": "application/json" }, keepalive: true }).catch(() => {});
    } catch (_) {}
  };
  const track = (name, data = {}) => {
    if (!AN_CFG.enabled) return;
    if (name === "vital" && data.metric) {
      anStore.vitals[data.metric] = data.value;
      const existing = analyticsEvents.find((x) => x.name === "vital" && x.data && x.data.metric === data.metric);
      if (existing) { existing.data.value = data.value; existing.ts = Date.now(); saveAn(); return; }
    }
    const ev = { name, data, path: location.pathname, ts: Date.now() };
    analyticsEvents.push(ev);
    if (analyticsEvents.length > 200) analyticsEvents.shift();
    anStore.counts[name] = (anStore.counts[name] || 0) + 1;
    if (name === "pageview") anStore.pageviews += 1;
    if (name === "js_error" || name === "api_error" || name === "form_error") anStore.errors += 1;
    if (name === "api_call" && typeof data.ms === "number") {
      anStore.apiMs.push(data.ms);
      if (anStore.apiMs.length > 80) anStore.apiMs.shift();
    }
    if (name === "scroll_depth" && data.pct > (anStore.maxScroll || 0)) anStore.maxScroll = data.pct;
    saveAn();
    if (AN_CFG.console) console.info("[Maxel Analytics]", name, data);
    if (AN_CFG.enabled) sendBeaconEv(ev);
    try { window.dispatchEvent(new CustomEvent("maxel:event", { detail: ev })); } catch (_) {}
  };
  const getStats = () => {
    const avgMs = anStore.apiMs.length ? Math.round(anStore.apiMs.reduce((a, b) => a + b, 0) / anStore.apiMs.length) : 0;
    const topEvents = Object.entries(anStore.counts).sort((a, b) => b[1] - a[1]).slice(0, 8);
    return { pageviews: anStore.pageviews, totalEvents: analyticsEvents.length, errors: anStore.errors, avgApiMs: avgMs, maxScroll: anStore.maxScroll || 0, vitals: anStore.vitals, topEvents, events: analyticsEvents };
  };
  const exportCsv = () => {
    const rows = [["timestamp","event","path","data"]].concat(analyticsEvents.map((e) => [new Date(e.ts).toISOString(), e.name, e.path, JSON.stringify(e.data || {}).replace(/"/g, '""')]));
    return rows.map((r) => r.map((c) => `"${c}"`).join(",")).join("\n");
  };
  const openAnalytics = () => {
    let ov = document.getElementById("maxel-an-ov");
    if (ov) { ov.remove(); }
    ov = document.createElement("div");
    ov.id = "maxel-an-ov";
    ov.setAttribute("role", "dialog");
    ov.setAttribute("aria-label", "Maxel Analytics Inspector");
    ov.style.cssText = "position:fixed;right:18px;bottom:18px;z-index:990;width:min(420px,calc(100vw - 36px));max-height:78vh;overflow:auto;background:#0f172a;color:#f1f5f9;border:1px solid rgba(148,163,184,.3);border-radius:16px;padding:18px;font:500 13px/1.4 system-ui,-apple-system,sans-serif;box-shadow:0 24px 64px rgba(0,0,0,.45)";
    const escHtml = (v) => String(v ?? "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&#39;");
    const renderOv = () => {
      const st = getStats();
      const vit = Object.entries(st.vitals).map(([k, v]) => `<span style="background:rgba(56,189,248,.16);color:#7dd3fc;padding:3px 8px;border-radius:6px;font-weight:700">${escHtml(k)}: ${escHtml(v)}</span>`).join(" ") || "<span style='color:#94a3b8'>Collecting…</span>";
      const maxC = Math.max(1, ...(st.topEvents.map((x) => x[1])));
      const bars = st.topEvents.map(([k, v]) => `<div style="display:flex;align-items:center;gap:8px;margin:4px 0"><span style="width:108px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:#cbd5e1">${escHtml(k)}</span><div style="flex:1;height:8px;background:rgba(255,255,255,.08);border-radius:4px;overflow:hidden"><div style="width:${Math.round((v/maxC)*100)}%;height:100%;background:#3b82f6"></div></div><b style="width:28px;text-align:right">${Number(v)||0}</b></div>`).join("");
      const feed = st.events.slice(-8).reverse().map((e) => `<div style="padding:5px 0;border-bottom:1px solid rgba(255,255,255,.08);display:flex;justify-content:space-between;gap:8px"><span style="color:#93c5fd;font-weight:600">${escHtml(e.name)}</span><span style="color:#94a3b8;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${escHtml(JSON.stringify(e.data||{}))}</span></div>`).join("");
      ov.innerHTML = `<div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:12px"><b style="font-size:15px">Maxel Analytics (0 cookies)</b><button type="button" id="mx-an-x" style="background:transparent;border:1px solid rgba(255,255,255,.2);color:#fff;width:28px;height:28px;border-radius:8px;cursor:pointer;font-size:16px">×</button></div>
        <div style="display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin-bottom:12px">
          <div style="background:rgba(255,255,255,.06);padding:8px;border-radius:10px"><div style="color:#94a3b8;font-size:10px">VIEWS</div><b style="font-size:17px">${st.pageviews}</b></div>
          <div style="background:rgba(255,255,255,.06);padding:8px;border-radius:10px"><div style="color:#94a3b8;font-size:10px">EVENTS</div><b style="font-size:17px">${st.totalEvents}</b></div>
          <div style="background:rgba(255,255,255,.06);padding:8px;border-radius:10px"><div style="color:#94a3b8;font-size:10px">API MS</div><b style="font-size:17px">${st.avgApiMs}</b></div>
          <div style="background:rgba(255,255,255,.06);padding:8px;border-radius:10px"><div style="color:#94a3b8;font-size:10px">SCROLL</div><b style="font-size:17px">${st.maxScroll}%</b></div>
        </div>
        <div style="margin-bottom:12px"><div style="color:#94a3b8;font-size:10px;margin-bottom:5px;letter-spacing:.06em">WEB VITALS</div><div style="display:flex;flex-wrap:wrap;gap:6px">${vit}</div></div>
        <div style="margin-bottom:12px"><div style="color:#94a3b8;font-size:10px;margin-bottom:4px;letter-spacing:.06em">TOP EVENTS</div>${bars}</div>
        <div style="margin-bottom:12px"><div style="color:#94a3b8;font-size:10px;margin-bottom:4px;letter-spacing:.06em">LIVE FEED</div>${feed}</div>
        <div style="display:flex;gap:8px;flex-wrap:wrap">
          <button type="button" id="mx-an-json" style="background:#2563eb;color:#fff;border:0;padding:6px 10px;border-radius:8px;font-weight:700;cursor:pointer">Export JSON</button>
          <button type="button" id="mx-an-csv" style="background:#0f766e;color:#fff;border:0;padding:6px 10px;border-radius:8px;font-weight:700;cursor:pointer">Export CSV</button>
          <button type="button" id="mx-an-clr" style="background:rgba(244,63,94,.2);color:#fda4af;border:1px solid rgba(244,63,94,.35);padding:6px 10px;border-radius:8px;font-weight:700;cursor:pointer">Clear</button>
        </div>`;
      const dl = (name, text, mime) => { const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([text], { type: mime })); a.download = name; a.click(); };
      ov.querySelector("#mx-an-x").onclick = () => ov.remove();
      ov.querySelector("#mx-an-json").onclick = () => dl("maxel-analytics.json", JSON.stringify(getStats(), null, 2), "application/json");
      ov.querySelector("#mx-an-csv").onclick = () => dl("maxel-analytics.csv", exportCsv(), "text/csv");
      ov.querySelector("#mx-an-clr").onclick = () => { analyticsEvents.length = 0; anStore.counts = {}; anStore.pageviews = 0; anStore.errors = 0; anStore.apiMs = []; anStore.maxScroll = 0; saveAn(); renderOv(); };
    };
    renderOv();
    document.body.appendChild(ov);
  };
  if (AN_CFG.enabled) {
    const sp = new URLSearchParams(location.search);
    const utm = {};
    for (const k of ["utm_source","utm_medium","utm_campaign","utm_term","utm_content"]) if (sp.get(k)) utm[k] = sp.get(k);
    track("pageview", Object.assign({ title: document.title, ref: document.referrer || "", w: window.innerWidth, h: window.innerHeight, lang: navigator.language || "" }, utm));
    document.addEventListener("click", (e) => {
      const tr = e.target.closest && e.target.closest("[data-sc-track]");
      if (tr) track(tr.getAttribute("data-sc-track"), { text: (tr.textContent || "").trim().slice(0, 40) });
      if (AN_CFG.outbound) {
        const a = e.target.closest && e.target.closest("a[href]");
        if (a && (a.protocol === "http:" || a.protocol === "https:") && a.origin !== location.origin) track("outbound_click", { url: a.href });
      }
    });
    if (AN_CFG.scroll) {
      const seen = new Set();
      window.__MAXEL_SCROLL_CB__ = () => {
        const max = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
        const pct = Math.min(100, Math.round((window.scrollY / max) * 100));
        for (const m of [25, 50, 75, 100]) if (pct >= m && !seen.has(m)) { seen.add(m); track("scroll_depth", { pct: m }); }
      };
    }
    if (AN_CFG.errors) {
      window.addEventListener("error", (e) => track("js_error", { msg: String(e.message || "").slice(0, 120) }));
      window.addEventListener("unhandledrejection", (e) => track("js_error", { msg: String(e.reason || "").slice(0, 120) }));
    }
    if (AN_CFG.vitals && typeof PerformanceObserver !== "undefined") {
      const obs = (type, cb) => { try { const po = new PerformanceObserver((l) => cb(l.getEntries())); po.observe({ type, buffered: true }); } catch (_) {} };
      obs("paint", (es) => { for (const e of es) if (e.name === "first-contentful-paint") track("vital", { metric: "FCP", value: Math.round(e.startTime) + "ms" }); });
      obs("largest-contentful-paint", (es) => { const e = es[es.length - 1]; if (e) track("vital", { metric: "LCP", value: Math.round(e.startTime) + "ms" }); });
      let cls = 0;
      obs("layout-shift", (es) => { for (const e of es) if (!e.hadRecentInput) cls += e.value; track("vital", { metric: "CLS", value: cls.toFixed(3) }); });
    }
    const startTs = Date.now();
    document.addEventListener("visibilitychange", () => {
      if (document.visibilityState === "hidden") track("time_on_page", { sec: Math.round((Date.now() - startTs) / 1000) });
    });
    if (AN_CFG.overlay) {
      window.addEventListener("keydown", (e) => { if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "a") { e.preventDefault(); openAnalytics(); } });
      if (sp.has("maxel-stats")) setTimeout(openAnalytics, 180);
    }
  }
  // Track hover duration on 3D product cards
  document.querySelectorAll("[data-sc-3d=\"card\"]").forEach((card) => {
    let enterTs = 0;
    const label = (card.querySelector("h3,h4,h2")?.textContent || "card").trim();
    card.addEventListener("pointerenter", () => { enterTs = performance.now(); });
    card.addEventListener("pointerleave", () => {
      if (enterTs) {
        const ms = Math.round(performance.now() - enterTs);
        if (ms > 150) track("card_hover_ms", { label, ms });
        enterTs = 0;
      }
    });
  });
  const setDepth = (v) => {
    const n = Math.max(0, Math.min(2, Number(v) || 0));
    document.documentElement.style.setProperty("--sc-depth", String(n));
    if (typeof S.depth === "number") { S.depth = n; document.querySelectorAll("[data-sc-depth-slider]").forEach((el) => el.value = String(n)); }
    track("depth_change", { depth: n });
  };
  const applyTheme = (mode) => {
    const next = mode === "dark" ? "dark" : "light";
    document.documentElement.setAttribute("data-maxel-theme", next);
    document.querySelectorAll("[data-sc-theme-toggle]").forEach((btn) => {
      const ico = btn.querySelector(".sc-tt-ico");
      if (ico) ico.textContent = next === "dark" ? "☀" : "☾";
      btn.setAttribute("aria-pressed", next === "dark" ? "true" : "false");
    });
  };
  const toggleEls = Array.from(document.querySelectorAll("[data-sc-theme-toggle]"));
  if (toggleEls.length) {
    let saved = null;
    try { saved = localStorage.getItem("maxel:site:theme"); } catch (_) {}
    const cur = saved || document.documentElement.getAttribute("data-maxel-theme") || (document.documentElement.dataset.scDefaultTheme || "light");
    applyTheme(cur);
    toggleEls.forEach((btn) => btn.addEventListener("click", () => {
      const now = document.documentElement.getAttribute("data-maxel-theme") === "dark" ? "light" : "dark";
      applyTheme(now);
      try { localStorage.setItem("maxel:site:theme", now); } catch (_) {}
      track("theme_toggle", { theme: now });
    }));
  }
  window.addEventListener("message", (e) => {
    if (e.data && e.data.type === "maxel-depth") setDepth(e.data.v);
  });
  const mcpBridge = {
    send: (tool, args = {}) => {
      try { window.parent.postMessage({ jsonrpc: "2.0", method: "tools/call", params: { name: tool, arguments: args } }, "*"); } catch (_) {}
    },
    notify: (method, params = {}) => {
      try { window.parent.postMessage({ jsonrpc: "2.0", method, params }, "*"); } catch (_) {}
    },
  };
  window.__MAXEL__ = { state: S, signals: SIG, motion: motionApi, api: apiHelper, mcp: mcpBridge, analytics: { events: analyticsEvents, track, stats: getStats, open: openAnalytics, exportCsv }, setDepth, subscribe: (fn) => subs.push(fn), refresh: update };
  update();
};
"##;
