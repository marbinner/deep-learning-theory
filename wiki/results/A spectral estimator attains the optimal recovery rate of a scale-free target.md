---
type: result
summary: "For a sum of even functions of orthogonal directions with power-law weights, the leading eigenvectors of one label-weighted matrix reach the optimal rate of recovery and find each direction at the optimal order of samples."
rigor: proved
kind: theorem
provenance: published
source: "[[defilippis2026optimal]]"
locator: "Theorem 3.6, Appendix A"
assumes: ["[[Gaussian inputs with the covariance scaled by the input dimension]]", "[[Scale-free sum of even ridge functions with a nonzero second Hermite coefficient]]", "[[Spectral estimator of target directions with a gap rule]]", "[[Samples proportional to the dimension, then many samples per dimension and many directions]]"]
independent-of: [architecture, initialization, objective]
uses: ["[[The optimal recovery error of a scale-free target falls as a power of the sample size and then as one over it]]"]
quantity: ["[[Weighted recovery error of the directions of a target]]"]
models: ["[[Multi-index models]]"]
about: ["[[Neural scaling laws]]", "[[Learning order from the data distribution]]"]
review: draft
---

Take the setting of [[The optimal recovery error of a scale-free target falls as a power of the sample size and then as one over it]], with link functions that are also strictly increasing on the positive half-line. Compute the [[Spectral estimator of target directions with a gap rule]], and set the rows for directions that it does not find to zero. Its [[Weighted recovery error of the directions of a target|weighted recovery error]] $E$ satisfies

$$E \asymp E_{\min},$$

where $E_{\min}$ is the smallest possible error, in every one of the four regimes of that result. The ratio $n/d$ at which it first finds the $k$-th direction is also of the optimal order, $k^{2\gamma}$ for $\gamma > 1/2$.

```quote
is the spectral estimator defined in 3.3, with ${\mathcal{T}}$ satisfying Assumption 3.4. Then, for $g_{k}$ strictly increasing on $(0,\infty)$, and $\alpha,m_{\star}\gg 1$, [...] and the spectral estimator’s $k$-critical threshold $\alpha^{\rm sp}_{k}$ satisfies $\alpha^{\rm sp}_{k}=\Theta_{k}(\alpha^{\rm Bayes}_{k})$.
```

> [!notation]
> - $P$ — the number of directions of the target. Here $P$ counts directions, not parameters.

## Proof

In the source, Appendix A.2. Each isolated eigenvalue of the matrix leaves the bulk at its own ratio $n/d$, as in the transition of Baik, Ben Arous and Péché, and the overlap of its eigenvector with a direction of the target is computed from the limit of the spectrum.

## Remarks

- Orders of magnitude are what is matched: constants may differ from the optimal ones.
- The directions need not appear in the order of their weights. The threshold of a direction also depends on its link function, so a direction with a smaller weight can appear first (Remark 3.7).
- The condition that the link functions increase on the positive half-line only puts the isolated eigenvalues on one side of the bulk. The source says that the theorem holds without it, by a small extension of the proof (Remark 3.8).
- The estimator is not trained. The source reads the matrix as what the first gradient steps on a two-layer network act with (Remark 3.5) and names SGD as an open direction (Section 4).
- In its simulation with $d = 2000$, $P = 10$, $\gamma = 1$ and $\sigma^2 = 0.5$, the measured error bends from one power law to the other near $n/d \approx 100$ (Fig. 1).
