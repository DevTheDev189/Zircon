/**
 * Offscreen 3D Minecraft Skin Pose Renderer.
 *
 * Uses a single lazy-initialized Three.js WebGLRenderer (never attached to the DOM)
 * to render posed full-body Minecraft skins (P1–P4) and matching matte silhouettes
 * directly to cached transparent PNG data URLs.
 */
import * as THREE from 'three';

const poseCache = new Map();
let sharedRenderer = null;
let sharedScene = null;
let sharedCamera = null;

function ensureRenderer(width = 280, height = 360) {
  if (!sharedRenderer) {
    sharedRenderer = new THREE.WebGLRenderer({
      alpha: true,
      antialias: true,
      preserveDrawingBuffer: true,
    });
    sharedRenderer.setPixelRatio(1);
    sharedRenderer.outputColorSpace = THREE.SRGBColorSpace;
  }
  sharedRenderer.setSize(width, height, false);

  if (!sharedScene) {
    sharedScene = new THREE.Scene();
    const ambient = new THREE.AmbientLight(0xffffff, 1.35);
    const keyLight = new THREE.DirectionalLight(0xffffff, 0.9);
    keyLight.position.set(22, 42, 34);
    const rimLight = new THREE.DirectionalLight(0xcbd5e1, 0.55);
    rimLight.position.set(-28, 18, -24);
    sharedScene.add(ambient, keyLight, rimLight);
  }

  if (!sharedCamera) {
    sharedCamera = new THREE.PerspectiveCamera(38, width / height, 0.1, 200);
    sharedCamera.position.set(0, 17, 74);
    sharedCamera.lookAt(0, 16.5, 0);
  } else {
    sharedCamera.aspect = width / height;
    sharedCamera.updateProjectionMatrix();
  }

  return { renderer: sharedRenderer, scene: sharedScene, camera: sharedCamera };
}

function faces(base, w, h, d) {
  const [bu, bv] = base;
  return {
    front: [bu + d, bv + d, w, h],
    back: [bu + d + w + d, bv + d, w, h],
    right: [bu, bv + d, d, h],
    left: [bu + d + w, bv + d, d, h],
    top: [bu + d, bv, w, d],
    bottom: [bu + d + w, bv, w, d],
  };
}

function createTexturedBox(w, h, d, atlas, material, texW = 64, texH = 64) {
  const geo = new THREE.BoxGeometry(w, h, d);
  const uv = geo.attributes.uv;
  // Three.js BoxGeometry face order: +x (left), -x (right), +y (top), -y (bottom), +z (front), -z (back)
  const order = ['left', 'right', 'top', 'bottom', 'front', 'back'];
  order.forEach((faceName, faceIdx) => {
    const [x, y, fw, fh] = atlas[faceName];
    const u0 = x / texW;
    const u1 = (x + fw) / texW;
    const v0 = 1 - (y + fh) / texH;
    const v1 = 1 - y / texH;
    const i = faceIdx * 4;
    uv.setXY(i + 0, u0, v1);
    uv.setXY(i + 1, u1, v1);
    uv.setXY(i + 2, u0, v0);
    uv.setXY(i + 3, u1, v0);
  });
  uv.needsUpdate = true;
  return new THREE.Mesh(geo, material);
}

function addOutlineMesh(parent, w, h, d, outlineMat, pad = 0.72) {
  const geo = new THREE.BoxGeometry(w + pad, h + pad, d + pad);
  const mesh = new THREE.Mesh(geo, outlineMat);
  mesh.position.copy(parent.position);
  return mesh;
}

function buildRig(material, variant = 'classic', outlineColor = null) {
  const slim = variant === 'slim';
  const armW = slim ? 3 : 4;
  const armX = slim ? 5.5 : 6;
  const outlineMat = outlineColor
    ? new THREE.MeshBasicMaterial({
        color: new THREE.Color(outlineColor),
        side: THREE.BackSide,
      })
    : null;

  const root = new THREE.Group();

  // Head pivot at neck (y = 24)
  const headPivot = new THREE.Group();
  headPivot.position.set(0, 24, 0);
  const head = createTexturedBox(8, 8, 8, faces([0, 0], 8, 8, 8), material);
  head.position.y = 4;
  const hat = createTexturedBox(8.7, 8.7, 8.7, faces([32, 0], 8, 8, 8), material);
  hat.position.y = 4;
  headPivot.add(head, hat);
  if (outlineMat) headPivot.add(addOutlineMesh(head, 8.7, 8.7, 8.7, outlineMat, 0.78));

  // Body
  const body = createTexturedBox(8, 12, 4, faces([16, 16], 8, 12, 4), material);
  body.position.y = 18;
  const jacket = createTexturedBox(8.5, 12.5, 4.5, faces([16, 32], 8, 12, 4), material);
  jacket.position.y = 18;
  root.add(body, jacket);
  if (outlineMat) root.add(addOutlineMesh(body, 8.5, 12.5, 4.5, outlineMat, 0.78));

  // Arms pivoted at shoulders (y = 23)
  const rArmPivot = new THREE.Group();
  rArmPivot.position.set(-armX, 23, 0);
  const rArm = createTexturedBox(armW, 12, 4, faces([40, 16], armW, 12, 4), material);
  rArm.position.y = -5;
  const rSleeve = createTexturedBox(armW + 0.5, 12.5, 4.5, faces([40, 32], armW, 12, 4), material);
  rSleeve.position.y = -5;
  rArmPivot.add(rArm, rSleeve);
  if (outlineMat) rArmPivot.add(addOutlineMesh(rArm, armW + 0.5, 12.5, 4.5, outlineMat, 0.72));

  const lArmPivot = new THREE.Group();
  lArmPivot.position.set(armX, 23, 0);
  const lArm = createTexturedBox(armW, 12, 4, faces([32, 48], armW, 12, 4), material);
  lArm.position.y = -5;
  const lSleeve = createTexturedBox(armW + 0.5, 12.5, 4.5, faces([48, 48], armW, 12, 4), material);
  lSleeve.position.y = -5;
  lArmPivot.add(lArm, lSleeve);
  if (outlineMat) lArmPivot.add(addOutlineMesh(lArm, armW + 0.5, 12.5, 4.5, outlineMat, 0.72));

  // Legs pivoted at hips (y = 12)
  const rLegPivot = new THREE.Group();
  rLegPivot.position.set(-2, 12, 0);
  const rLeg = createTexturedBox(4, 12, 4, faces([0, 16], 4, 12, 4), material);
  rLeg.position.y = -6;
  const rPant = createTexturedBox(4.4, 12.4, 4.4, faces([0, 32], 4, 12, 4), material);
  rPant.position.y = -6;
  rLegPivot.add(rLeg, rPant);
  if (outlineMat) rLegPivot.add(addOutlineMesh(rLeg, 4.4, 12.4, 4.4, outlineMat, 0.72));

  const lLegPivot = new THREE.Group();
  lLegPivot.position.set(2, 12, 0);
  const lLeg = createTexturedBox(4, 12, 4, faces([16, 48], 4, 12, 4), material);
  lLeg.position.y = -6;
  const lPant = createTexturedBox(4.4, 12.4, 4.4, faces([0, 48], 4, 12, 4), material);
  lPant.position.y = -6;
  lLegPivot.add(lLeg, lPant);
  if (outlineMat) lLegPivot.add(addOutlineMesh(lLeg, 4.4, 12.4, 4.4, outlineMat, 0.72));

  root.add(headPivot, rArmPivot, lArmPivot, rLegPivot, lLegPivot);
  return { root, headPivot, rArmPivot, lArmPivot, rLegPivot, lLegPivot, outlineMat };
}

function applyPose(rig, poseIndex = 0) {
  const p = poseIndex % 4;
  if (p === 0) {
    // P1: Photo-tight confident host stance (angled slightly inward)
    rig.root.rotation.y = 0.22;
    rig.headPivot.rotation.set(-0.04, -0.1, 0.03);
    rig.rArmPivot.rotation.set(-0.14, 0, -0.08);
    rig.lArmPivot.rotation.set(0.12, 0, 0.06);
    rig.rLegPivot.rotation.set(0.06, 0, -0.02);
    rig.lLegPivot.rotation.set(-0.06, 0, 0.02);
  } else if (p === 1) {
    // P2: Compact action lean (arms tucked, angled toward center)
    rig.root.rotation.y = -0.24;
    rig.headPivot.rotation.set(-0.06, 0.14, -0.03);
    rig.rArmPivot.rotation.set(-0.48, 0.12, -0.08);
    rig.lArmPivot.rotation.set(-0.42, -0.12, 0.08);
    rig.rLegPivot.rotation.set(-0.14, 0, -0.02);
    rig.lLegPivot.rotation.set(0.16, 0, 0.02);
  } else if (p === 2) {
    // P3: Relaxed confident lookout stance (natural arm swing, gentle head tilt)
    rig.root.rotation.y = 0.28;
    rig.headPivot.rotation.set(-0.04, -0.18, 0.06);
    rig.rArmPivot.rotation.set(0.24, 0, -0.06);
    rig.lArmPivot.rotation.set(-0.36, 0, 0.08);
    rig.rLegPivot.rotation.set(0.14, 0, -0.02);
    rig.lLegPivot.rotation.set(-0.14, 0, 0.02);
  } else {
    // P4: Compact inward stride
    rig.root.rotation.y = -0.22;
    rig.headPivot.rotation.set(0.03, 0.12, -0.05);
    rig.rArmPivot.rotation.set(0.32, 0, -0.08);
    rig.lArmPivot.rotation.set(-0.34, 0, 0.08);
    rig.rLegPivot.rotation.set(-0.22, 0, -0.02);
    rig.lLegPivot.rotation.set(0.22, 0, 0.02);
  }
}

function loadImage(src) {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => resolve(img);
    img.onerror = (err) => reject(err);
    img.src = src;
  });
}

function disposeGroup(group) {
  group.traverse((obj) => {
    if (obj.geometry) obj.geometry.dispose();
  });
}

/**
 * Renders a posed stylized silhouette for an unassigned player slot.
 */
export function renderSilhouettePose(poseIndex = 0, options = {}) {
  const width = options.width || 280;
  const height = options.height || 360;
  const tint = options.tint || '#475569';
  const cacheKey = `silhouette|${poseIndex}|${tint}|${width}x${height}`;
  if (poseCache.has(cacheKey)) return poseCache.get(cacheKey);

  try {
    const { renderer, scene, camera } = ensureRenderer(width, height);
    const mat = new THREE.MeshStandardMaterial({
      color: new THREE.Color(tint),
      emissive: new THREE.Color(tint),
      emissiveIntensity: 0.22,
      roughness: 0.55,
      metalness: 0.12,
    });
    const rig = buildRig(mat, 'classic');
    applyPose(rig, poseIndex);
    scene.add(rig.root);
    renderer.render(scene, camera);
    const dataUrl = renderer.domElement.toDataURL('image/png');
    scene.remove(rig.root);
    disposeGroup(rig.root);
    mat.dispose();
    poseCache.set(cacheKey, dataUrl);
    return dataUrl;
  } catch {
    return null;
  }
}

/**
 * Renders a player's 64x64 Minecraft skin in one of 4 distinct full-body poses (0..3).
 */
export async function renderSkinPose(skinUrl, poseIndex = 0, variant = 'classic', options = {}) {
  const width = options.width || 280;
  const height = options.height || 360;
  const outlineColor = options.outlineColor || null;
  if (!skinUrl) return renderSilhouettePose(poseIndex, options);

  const cacheKey = `${skinUrl.slice(0, 96)}:${skinUrl.length}|${variant}|${poseIndex}|${outlineColor || 'none'}|${width}x${height}`;
  if (poseCache.has(cacheKey)) return poseCache.get(cacheKey);

  try {
    const img = await loadImage(skinUrl);
    const tex = new THREE.Texture(img);
    tex.magFilter = THREE.NearestFilter;
    tex.minFilter = THREE.NearestFilter;
    tex.generateMipmaps = false;
    tex.colorSpace = THREE.SRGBColorSpace;
    tex.needsUpdate = true;

    const { renderer, scene, camera } = ensureRenderer(width, height);
    const mat = new THREE.MeshStandardMaterial({
      map: tex,
      transparent: true,
      alphaTest: 0.1,
      side: THREE.DoubleSide,
      roughness: 0.92,
      metalness: 0.0,
    });
    const rig = buildRig(mat, variant, outlineColor);
    applyPose(rig, poseIndex);
    scene.add(rig.root);
    renderer.render(scene, camera);
    const dataUrl = renderer.domElement.toDataURL('image/png');

    scene.remove(rig.root);
    disposeGroup(rig.root);
    mat.dispose();
    if (rig.outlineMat) rig.outlineMat.dispose();
    tex.dispose();

    poseCache.set(cacheKey, dataUrl);
    return dataUrl;
  } catch {
    return renderSilhouettePose(poseIndex, options);
  }
}

export function clearPoseCache() {
  poseCache.clear();
}
