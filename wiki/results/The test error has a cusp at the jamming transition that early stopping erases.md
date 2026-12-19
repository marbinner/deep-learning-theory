---
type: result
summary: On MNIST the test error decreases, then rises to a cusp at the transition, then decreases slowly again; early stopping erases the cusp.
rigor: empirical
provenance: published
source: "[[spigler2020jamming]]"
locator: "Section 4, Figure 4"
assumes: ["[[Hinge loss]]", "[[Proper initialization leads to zero loss]]"]
unreported: []
shows: []
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Location of the interpolation peak]]"]
review: draft
---

Let the data be MNIST pictures of even and odd digits, projected onto their first $d = 10$ principal components, and the network a fully connected network with [[Hinge loss]] trained by gradient descent, at fixed $P = 50000$ and varying $N$. **The generalization error decreases when $N \ll N^\star$, increases and culminates in a cusp at $N \approx N^\star$ that early stopping erases, and then decreases slowly again in the over-parametrized phase; over-fitting, the rise of the test error at late times, is a weak effect at small and large $N$ and becomes very significant at intermediate $N$.**

```quote
Reference point for fitting and generalization: There exists a critical curve $N^{*}(P)$ on the $N$-$P$ plane above which the global minima of the landscape become accessible. The curve also appears to be linked to the generalization potential of the model. We show that in the cases that we considered, (i) the generalization error decreases when $N\ll N^{*}$; then (ii) it increases and culminates in a cusp at $N\approx N^{*}$ that is erased by early stopping, most useful in this region; finally, (iii) in the over-parametrized phase, it monotonically decreases, although very slowly.
```

> [!notation]
> - $N^\star$ — the number of parameters at which the loss obtained after training approaches zero as $N$ is increased: the location of the transition; for smaller $N$ the loss stalls at a positive value.

## Method

The source trains networks at fixed $P = 50000$ for a fixed number of gradient descent steps, at different values of $N$ above, at and below the transition, and records the test error over training time and at the end of training against the smallest test error achieved during training.

## Remarks

- On [[Location of the interpolation peak]]: On MNIST with a fully connected network trained by gradient descent on the hinge loss, at fixed $P = 50000$ and varying $N$, the test error rises to a cusp at $N \approx N^\star$ — the number of parameters at which the training loss first approaches zero — and early stopping erases the cusp, so the source locates a test-error peak at the point where training error first reaches approximately zero; the source never uses the words "feature" or "feature learning", it sweeps the size of the network — the width at fixed depth — and it tests no early-epoch predictor.

The cusp is the empirical signature of the jamming transition in the generalization error, and the source identifies the region where the classical phenomenon of over-fitting takes place as the vicinity of the transition. The statement is about gradient descent without early stopping; with early stopping the cusp disappears.
