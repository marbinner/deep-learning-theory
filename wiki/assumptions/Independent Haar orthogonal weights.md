---
type: assumption
summary: Every weight matrix of the network is drawn independently from the Haar probability measure on the orthogonal group, scaled by a deterministic constant, so that the weights are invariant under orthogonal transformations.
axis: initialization
source: "[[collins2022asymptotic]]"
locator: "Section 2.1, conditions (d2)-(d3)"
review: draft
---

Every weight matrix $W^{(l)}$ of the network is drawn independently from the Haar probability measure on the orthogonal group, scaled by a deterministic constant $\sigma_w^{(l)}$: $W^{(l)} = \sigma_w^{(l)} O^{(l)}$ with $O^{(l)}$ Haar distributed, and the weight matrices are independent of the input and of each other. The source sets the biases of the network to zero "to simplify the analysis". The Haar measure is the uniform distribution over the orthogonal group, invariant under left and right multiplication by any fixed orthogonal matrix.

```quote
Lastly, we assume that each $W_{\ell}$ ($\ell=1,\dots,L$) be independent Haar orthogonal random matrices and further consider the following condition (d1), …, (d4) on distributions. [...] Each weight matrix $W_{\ell}$ ($\ell=1,\dots,L$) satisfies

$\displaystyle W_{\ell}=\sigma_{w,\ell}O_{\ell},$

where $O_{\ell}~(\ell=1,\dots,L)$ are independent orthogonal matrices distributed with the Haar probability measure and $\sigma_{w,\ell}>0$.

- (d3) For fixed $N$, the family (2.5) $\displaystyle(x^{0},W_{1},\dots,W_{L})$ is independent.
```

## Remarks

- This is the condition the main theorem of [[collins2022asymptotic]] assumes; the proof uses the unitary invariance of the Haar measure and the freeness of independent Haar unitaries. The paper's introduction says several works "prove or treat the asymptotic freeness with Gaussian initialization [6, 29, 30, 16]"; its Section 6 singles out [6] (freeness for Gaussian initialization with ReLU activation) and [29, 30] (freeness for Gaussian initialization, "which relies on Gaussianity") as the proving references, and says the paper's own proof, relying on orthogonal invariance, "covers and generalizes the GOE case".
- The related initialization condition of [[pennington2017resurrecting]] is the scaled orthogonal ensemble, its weights "drawn from a uniform distribution over scaled orthogonal matrices" with $(W^{l})^{\top} W^{l} = \sigma_{w}^{2} I$ (one of the two ensembles it computes over, with the Gaussian); that paper's results are not asymptotic-freeness results but S-transform formulas, computed in the large-width limit without proving freeness. The freeness of the Haar case is what [[collins2022asymptotic]] proves, and its Corollary 5.1 resolves "an unproven result in [18]" — its reference [18] being Pennington, Schoenholz and Ganguli, "The emergence of spectral universality in deep networks" (AISTATS 2018), which this wiki has no paper note for.
- The Haar condition is on the initialization only; it says nothing about training.