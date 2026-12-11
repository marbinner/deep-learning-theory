---
type: assumption
summary: Each training input is drawn from the unit cube [0,1]^d, the label is the value of the target at the input plus independent standard normal noise.
axis: data
source: "[[schmidt2020nonparametric]]"
locator: "Model (1), Section 1"
review: draft
---

Each training input is drawn from the unit cube $[0,1]^d$, and the label at an input is the value of the target function at the input plus a standard normal noise variable; the noise variables are independent of the inputs.

```quote
In the nonparametric regression model with random covariates in the unit hypercube, we observe $n$ i.i.d. vectors $\mathbf{X}_{i}\in[0,1]^{d}$ and $n$ responses $Y_{i}\in\mathbb{R}$ from the model [...] The noise variables $\varepsilon_{i}$ are assumed to be i.i.d. standard normal and independent of $(\mathbf{X}_{i})_{i}.$
```

## Remarks

- Theorems 1 and 3 are stated for model (1) by name; the wavelet comparison of [[Wavelet series estimators are suboptimal on a single-index target]] takes the uniform design within it, which model (1) allows but does not state (Section 5).
- The condition fixes where the inputs live, $[0,1]^d$, but not their distribution inside the cube; the lower bound additionally needs the density of the inputs bounded above and below ([[Inputs with a density bounded above and below on the cube]]).