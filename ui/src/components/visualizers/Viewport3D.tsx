import React, { useEffect, useRef } from "react";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { cpScalarRgb, getChartPalette, APP_STYLES } from "../../config/theme";
import type { Mesh3dPayload, SurfaceShadingMode } from "../../types/cfd";

interface Viewport3DProps {
  mesh: Mesh3dPayload | null;
  shading: SurfaceShadingMode;
  theme: "dark" | "light";
  resetNonce: number;
}

export function Viewport3D({ mesh, shading, theme, resetNonce }: Viewport3DProps): React.ReactElement {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const camResetRef = useRef<(() => void) | null>(null);

  useEffect(() => {
    const container = hostRef.current;
    if (!container || !mesh || mesh.positions.length === 0) return;

    const pal = getChartPalette(theme);
    const width = Math.max(container.clientWidth, 300);
    const height = Math.max(container.clientHeight, 320);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(pal.viewportBg);

    const camera = new THREE.PerspectiveCamera(42, width / height, 0.01, 500);
    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    renderer.setSize(width, height);
    container.replaceChildren(renderer.domElement);

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.08;

    const bounds = mesh.bounds;
    const cx = 0.5 * (bounds[0] + bounds[1]);
    const cy = 0.5 * (bounds[2] + bounds[3]);
    const cz = 0.5 * (bounds[4] + bounds[5]);
    const diag = Math.max(bounds[1] - bounds[0], bounds[3] - bounds[2], bounds[5] - bounds[4], 0.5);

    const fitCamera = (): void => {
      camera.position.set(cx + diag * 0.9, cy + diag * 0.75, cz + diag * 0.65);
      controls.target.set(cx, cy, cz);
      controls.update();
    };
    camResetRef.current = fitCamera;
    fitCamera();

    scene.add(new THREE.AmbientLight(0xffffff, 0.68));
    const keyLight = new THREE.DirectionalLight(0xffffff, 0.92);
    keyLight.position.set(cx + diag * 2, cy + diag * 2, cz + diag * 2);
    scene.add(keyLight);

    const grid = new THREE.GridHelper(Math.max(4, Math.ceil(diag * 2.5)), 24, pal.viewportGridMajor, pal.viewportGridMinor);
    grid.position.set(cx, cy - diag * 0.35, cz);
    scene.add(grid);

    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute("position", new THREE.Float32BufferAttribute(mesh.positions, 3));
    geometry.setIndex(mesh.indices);
    geometry.computeVertexNormals();

    const scalars = shading === "axial" ? mesh.axialScalars : mesh.cpScalars;
    const [lo, hi] = shading === "axial" ? [0, 1] : mesh.cpRange;
    const span = Math.max(hi - lo, 1e-5);
    const colors = new Float32Array(mesh.vertexCount * 3);
    for (let i = 0; i < mesh.vertexCount; i += 1) {
      const scalarVal = scalars[i] ?? 0;
      const norm = (scalarVal - lo) / span;
      const [r, g, b] = cpScalarRgb(norm);
      colors[i * 3] = r;
      colors[i * 3 + 1] = g;
      colors[i * 3 + 2] = b;
    }
    geometry.setAttribute("color", new THREE.BufferAttribute(colors, 3));

    const material = new THREE.MeshStandardMaterial({
      vertexColors: shading !== "wireframe",
      wireframe: shading === "wireframe",
      color: shading === "wireframe" ? pal.accent : 0xffffff,
      roughness: 0.42,
      metalness: 0.12,
      side: THREE.DoubleSide,
    });
    const meshObj = new THREE.Mesh(geometry, material);
    scene.add(meshObj);

    const ro = new ResizeObserver(() => {
      const nw = Math.max(container.clientWidth, 300);
      const nh = Math.max(container.clientHeight, 320);
      camera.aspect = nw / nh;
      camera.updateProjectionMatrix();
      renderer.setSize(nw, nh);
    });
    ro.observe(container);

    let frameId = 0;
    const animate = (): void => {
      frameId = requestAnimationFrame(animate);
      controls.update();
      renderer.render(scene, camera);
    };
    animate();

    return (): void => {
      cancelAnimationFrame(frameId);
      ro.disconnect();
      controls.dispose();
      geometry.dispose();
      material.dispose();
      renderer.dispose();
      container.replaceChildren();
    };
  }, [mesh, shading, theme]);

  useEffect(() => {
    if (resetNonce > 0 && camResetRef.current) {
      camResetRef.current();
    }
  }, [resetNonce]);

  return <div ref={hostRef} data-testid="cfd.viewport_3d" style={APP_STYLES.viewportFrame} />;
}
