import initWasm, {
  dither_rgba_default,
  dither_rgba_with_options,
} from "./pkg/foo.js";

const statusEl = document.getElementById("status");
const fileInput = document.getElementById("file-input");
const ditherBtn = document.getElementById("dither-btn");

const gammaSlider = document.getElementById("gamma");
const thresholdSlider = document.getElementById("threshold");
const diffusionSlider = document.getElementById("diffusion");
const shadowSlider = document.getElementById("shadow");
const serpentineCheckbox = document.getElementById("serpentine");

const gammaValue = document.getElementById("gamma-value");
const thresholdValue = document.getElementById("threshold-value");
const diffusionValue = document.getElementById("diffusion-value");
const shadowValue = document.getElementById("shadow-value");

const inputCanvas = document.getElementById("input-canvas");
const outputCanvas = document.getElementById("output-canvas");
const inputCtx = inputCanvas.getContext("2d");
const outputCtx = outputCanvas.getContext("2d");

let wasmReady = false;
let currentImage;

const formatFloat = (value) => Number.parseFloat(value).toFixed(2);

const updateLabels = () => {
  gammaValue.textContent = formatFloat(gammaSlider.value);
  thresholdValue.textContent = formatFloat(thresholdSlider.value);
  diffusionValue.textContent = formatFloat(diffusionSlider.value);
  shadowValue.textContent = formatFloat(shadowSlider.value);
};

updateLabels();

const setStatus = (message) => {
  statusEl.textContent = message;
};

const enableControls = (enabled) => {
  ditherBtn.disabled = !enabled;
};

const loadImage = async (file) => {
  const dataUrl = await new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result);
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });

  const image = await new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = (error) => reject(error);
    img.src = dataUrl;
  });

  return image;
};

const drawToCanvas = (img) => {
  inputCanvas.width = img.width;
  inputCanvas.height = img.height;
  outputCanvas.width = img.width;
  outputCanvas.height = img.height;
  inputCtx.drawImage(img, 0, 0);
  outputCtx.clearRect(0, 0, outputCanvas.width, outputCanvas.height);
};

const ditherImage = async () => {
  if (!wasmReady || !currentImage) {
    return;
  }

  const width = inputCanvas.width;
  const height = inputCanvas.height;
  const rgba = inputCtx.getImageData(0, 0, width, height);

  const gamma = Number.parseFloat(gammaSlider.value);
  const threshold = Number.parseFloat(thresholdSlider.value);
  const diffusionStrength = Number.parseFloat(diffusionSlider.value);
  const shadowLift = Number.parseFloat(shadowSlider.value);
  const serpentine = serpentineCheckbox.checked;

  setStatus("Running dithering in wasm…");

  try {
    const grayBytes =
      gamma === 2.2 &&
      threshold === 0.5 &&
      diffusionStrength === 1.0 &&
      shadowLift === 0.0 &&
      serpentine
        ? dither_rgba_default(rgba.data, width, height)
        : dither_rgba_with_options(
            rgba.data,
            width,
            height,
            gamma,
            threshold,
            diffusionStrength,
            shadowLift,
            serpentine,
          );

    const outputPixels = new Uint8ClampedArray(width * height * 4);
    for (let i = 0; i < grayBytes.length; i += 1) {
      const gray = grayBytes[i];
      const offset = i * 4;
      outputPixels[offset] = gray;
      outputPixels[offset + 1] = gray;
      outputPixels[offset + 2] = gray;
      outputPixels[offset + 3] = 255;
    }

    const outputImageData = new ImageData(outputPixels, width, height);
    outputCtx.putImageData(outputImageData, 0, 0);
    setStatus("Dithering complete.");
  } catch (error) {
    console.error(error);
    setStatus(`Failed to dither image: ${error}`);
  }
};

const wireSlider = (slider, update) => {
  slider.addEventListener("input", () => {
    update();
  });
};

wireSlider(gammaSlider, updateLabels);
wireSlider(thresholdSlider, updateLabels);
wireSlider(diffusionSlider, updateLabels);
wireSlider(shadowSlider, updateLabels);

fileInput.addEventListener("change", async (event) => {
  const [file] = event.target.files;
  if (!file) {
    currentImage = undefined;
    enableControls(false);
    return;
  }

  setStatus("Loading image…");
  try {
    currentImage = await loadImage(file);
    drawToCanvas(currentImage);
    setStatus("Image ready. Adjust the sliders and click Dither.");
    enableControls(true);
  } catch (error) {
    console.error(error);
    setStatus(`Failed to load image: ${error}`);
    enableControls(false);
  }
});

ditherBtn.addEventListener("click", () => {
  void ditherImage();
});

const bootstrap = async () => {
  try {
    await initWasm();
    wasmReady = true;
    setStatus("Wasm module ready. Load an image to get started.");
  } catch (error) {
    console.error(error);
    setStatus(`Failed to initialise wasm module: ${error}`);
  }
};

void bootstrap();
