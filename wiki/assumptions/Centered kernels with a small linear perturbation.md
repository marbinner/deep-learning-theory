---
type: assumption
summary: The kernels of the Deep RFM analysis are centered and equal to the dot-product kernel plus a small multiple of the identity.
axis: objective
source: "[[beaglehole2024average]]"
locator: "Section 5.1"
review: draft
---

The predictor kernel $\widehat{k}$ and the feature-map kernel $k_{\mathrm{map}}$ of the Deep RFM analysis are centered, with no constant term, and each is the dot-product kernel plus a positive multiple of the identity: $\widehat{k} = X^\top X + \widehat{\lambda} I$ and $k_{\mathrm{map}} = X^\top X + \lambda_{\mathrm{map}} I$. The two parameters $\widehat{\lambda}$ and $\lambda_{\mathrm{map}}$ measure how far each kernel is from the linear kernel; the source's main theorem requires $\widehat{\lambda}$ small relative to $\lambda_{\mathrm{map}}$ and to the sample size.

```quote
Following Adlam and Pennington (2020), for additional simplicity we consider centered kernels, where $\gamma=0$. These kernels are defined to have the form $\widehat{k}=X^{\top}X+\widehat{\lambda}I$ and $k_{\mathrm{map}}=X^{\top}X+\lambda_{\mathrm{map}}I$. [...] We will show that Deep RFM exhibits exponential convergence to DNC, and the convergence rate depends on the ratio $\widehat{\lambda}/\lambda_{\mathrm{map}}$.
```

> [!notation]
> - $\widehat{\lambda}$ — the perturbation parameter of the predictor kernel of the Deep RFM analysis: how far the kernel of the ridgeless regression at each layer is from the dot-product kernel.
> - $\lambda_{\mathrm{map}}$ — the perturbation parameter of the feature-map kernel of the Deep RFM analysis: how far the kernel of the random feature map is from the dot-product kernel.

## Remarks

- The form comes from the high-dimensional approximation of non-linear kernel matrices, in which the kernel matrix of the data is approximated by a constant times the all-ones matrix plus the data Gram matrix plus a multiple of the identity, that several works derive for high-dimensional data under mild conditions on the kernel and the data; the condition says the approximation holds with these two specific kernels and no constant term.
- The ratio $\widehat{\lambda}/\lambda_{\mathrm{map}}$ sets the rate: a small $\widehat{\lambda}$ makes the regression at each layer close to interpolating linear regression, the setting in which one application of the AGOP collapses the data, and a small $\lambda_{\mathrm{map}}$ makes the data hard to separate linearly, so the predictor is significantly non-linear and deviates from that setting.
- The condition is on the kernels used in the analysis, which is why its `axis` is the objective: it says what the regression at each layer minimizes against, not a property of the data alone.