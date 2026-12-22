---
type: assumption
summary: "The trained linear map of the inputs starts as the identity divided by the square root of the input dimension, and all output weights start at zero."
axis: initialization
source: "[[turnbull2026feature]]"
locator: "Appendix A"
models: ["[[Two-layer network]]"]
review: draft
---

The first layer of the model is a trained $d\times d$ matrix, which starts at $\frac1{\sqrt d}I_d$. All output weights start at zero. In the form that has one weight for each input direction, these weights all start at the value $1/\sqrt d$.

```quote
For the SFN and DPR, we initialize ${\bm{A}}=\frac{1}{\sqrt{d}}{\bm{I}}_{d}$ and zero out the readout tensors ${\bm{B}}^{(\ell)}$. All three models train with online SGD on streamed Gaussian data.
```

## Remarks

- The networks that the source compares with the model start with Gaussian input weights of variance $1/d$ and zero output weights. In the model the spread of the input weights between units is gone.
