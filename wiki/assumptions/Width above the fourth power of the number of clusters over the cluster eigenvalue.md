---
type: assumption
summary: The number of hidden units is at least a constant times the square of the norm of the cluster-center matrix over the fourth power of the smallest eigenvalue of the neural net cluster covariance.
axis: architecture
source: "[[li2019gradient]]"
locator: "Theorem 2.2"
review: draft
---

The one-hidden-layer network has at least

$$m \ge C_\Gamma \frac{N_{\mathrm{cl}}^2 \lVert C \rVert^4}{\lambda_{\min}(C)^4}$$

hidden units, where $N_{\mathrm{cl}}$ is the number of clusters, $C$ the matrix of the cluster centers, $\lVert C \rVert$ its largest singular value, $\lambda_{\min}(C)$ the smallest eigenvalue of the neural net cluster covariance of [[li2019gradient]], and $C_\Gamma$ a constant that depends on the bound $\Gamma$ on the activation and its first two derivatives. The width is independent of the sample size $n$: the source reads it as capacity to fit the cluster centers and their true labels, and the quantity $N_{\mathrm{cl}}^2 \lVert C \rVert^4$ it bounds lies between $N_{\mathrm{cl}}^2$ and $N_{\mathrm{cl}}^4$; for incoherent centers with $N_{\mathrm{cl}} \ge d$ the number of parameters $m \times d$ scales as $d N_{\mathrm{cl}}^2 \lVert C \rVert^4 \lesssim N_{\mathrm{cl}}^4$ (Section 2 of [[li2019gradient]]).

```quote
Furthermore, assume the number of hidden units obey

$\displaystyle k\geq C_{\Gamma}\frac{K^{2}\|{\bm{C}}\|^{4}}{\lambda({\bm{C}})^{4}},$

with $\lambda(\bm{C})$ be the minimum cluster eigenvalue per Definition 2.1. [...] If cluster centers are incoherent (e.g. random) and $K\geq d$, the required number of parameters in the network ($k\times d$) scales as $dK^{2}\|{\bm{C}}\|^{4}\lesssim K^{4}$.
```

> [!notation]
> - $C_\Gamma$ — a constant that depends on $\Gamma$ only.
> - $\Gamma$ — the bound on the activation and its first two derivatives.
> - $N_{\mathrm{cl}}$ — the number of clusters, as declared in [[Clusterable inputs with separated class labels]].

## Remarks

- The source writes the width as `k`; this note writes it $m$, the wiki's symbol for a width, to keep $k$ free.
- The source attaches "incoherent" to the parameter count, not to the width range; its own sentence for it is in the quote below.
- The condition restricts the architecture only: it says nothing about the data beyond what the clusterable dataset fixes.