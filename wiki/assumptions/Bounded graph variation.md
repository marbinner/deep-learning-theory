---
type: assumption
summary: "The reward over states is smooth over the transition graph: its graph total variation squared is bounded by a constant times its squared L2 norm."
axis: target
source: "[[chandrasekar2026laplacian]]"
locator: "Appendix B.1.1, Equation (10)"
uses: ["[[Laplacian basis]]"]
review: draft
---

Let $M$ be a [[Discounted Markov decision process]] with the Laplacian basis of a fixed policy $g_0$ of [[Laplacian basis]] and eigenvalues $\kappa_i$ of its graph Laplacian, and let $r_{\mathrm{s}}:\mathcal{S}\to\mathbb{R}$ be a reward that depends on the state only. The reward has **bounded graph variation** when there is a constant $C_{\mathrm{TV}}$ with $0<C_{\mathrm{TV}}\ll\kappa_{|\mathcal{S}|}$ such that

$$\lVert r_{\mathrm{s}}\rVert_G^2\leq C_{\mathrm{TV}}\lVert r_{\mathrm{s}}\rVert_2^2,$$

where $\lVert r_{\mathrm{s}}\rVert_G$ is its [[Graph total variation]] and $\lVert r_{\mathrm{s}}\rVert_2$ its Euclidean norm as a vector over states.

```quote
A signal $f$ exhibits bounded variation if there exists a constant $0<C\ll\lambda_{|\mathscr{V}|}$ satisfying

$$\|f\|_{G}^{2}\leq C\cdot\|f\|^{2},$$

(10)

where $\|f\|$ denotes the standard $\ell_{2}$ norm of $f$ viewed as a vector over the vertices. This condition ensures that the signal exhibits controlled variability with respect to the underlying graph topology.
```

> [!notation]
> - $r_{\mathrm{s}}$ — the state-dependent reward function.
> - $C_{\mathrm{TV}}$ — the constant bounding the squared graph total variation relative to the squared Euclidean norm.
> - $G$ — the subscript of the graph total variation norm.

## Remarks

- The source writes the signal as `f`, the Euclidean norm as `\|f\|` and the constant as `C`; this note writes $r_{\mathrm{s}}$ and $C_{\mathrm{TV}}$, because `f` is the wiki's target function and `C` is a concentratability coefficient elsewhere on the wiki. The source's condition is that the graph total variation of the function is controlled relative to its norm, so it varies gradually across the transition graph.
