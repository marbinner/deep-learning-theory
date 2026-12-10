---
type: definition
kind: quantity
summary: The Barron norm of a function is the first moment of the magnitude of its Fourier transform, and it bounds the approximation error of a one-layer network.
source: "[[mukerjee2026approximation]]"
locator: "Definition 2.2"
review: draft
---

For a function $f$ that admits the Fourier representation

$$f(x)=\int_{\mathbb{R}^d} \mathrm{e}^{\mathrm{i} w^\top x}\,\widetilde{f}(w)\,\mathrm{d}w,$$

with $\widetilde{f}$ complex-valued, the **Barron norm** is

$$\lVert f\rVert_{\mathrm{B}} := \int_{\mathbb{R}^d} \lVert w\rVert\,\lvert\widetilde{f}(w)\rvert\,\mathrm{d}w .$$

It is the first moment of the magnitude distribution of the Fourier transform, and it is finite exactly for the functions whose Fourier transform of the gradient is integrable.

> [!notation]
> - $\mathrm{B}$ — the Barron norm of a function: the first moment of the magnitude of its Fourier transform.
> - $\widetilde{f}$ — the Fourier transform.

```quote
Definition 2.2 (Barron norm) . Let $f:\mathbb{R}^{d}\to\mathbb{R}$ be a function admitting a Fourier representation

$$f(\mathbf{x})=\int_{\mathbb{R}^{d}}e^{\iota\mathbf{w}^{\top}\mathbf{x}}\,\widetilde{f}(\mathbf{w})\,d\mathbf{w},$$

where $\widetilde{f}:\mathbb{R}^{d}\to\mathbb{C}$ is a complex-valued function. Define the Barron norm of $f$ by

$$\|f\|_{B}:=\int_{\mathbb{R}^{d}}\|\mathbf{w}\|\,|\widetilde{f}(\mathbf{w})|\,d\mathbf{w},$$

where $\|\mathbf{w}\|=(\mathbf{w}^{\top}\mathbf{w})^{1/2}$ is the Euclidean norm.
```

## Remarks

- The survey writes the imaginary unit as `\iota` and the norm as `\|f\|_B`; this wiki writes $\mathrm{i}$ and $\lVert f\rVert_{\mathrm{B}}$.
- A finite Barron norm implies that the function is continuously differentiable and that its gradient has an integrable Fourier representation.
