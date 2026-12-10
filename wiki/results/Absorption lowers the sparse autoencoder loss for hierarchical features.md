---
type: result
summary: For two hierarchical features, a family of encoder and decoder directions reconstructs every activation exactly while its sparsity loss falls linearly in the degree of absorption.
rigor: proved
kind: proposition
provenance: published
source: "[[chanin2024absorption]]"
locator: "Appendix A.2, Propositions 1 and 2 and the Corollary"
assumes: ["[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Mutually orthogonal features of unit norm]]", "[[A child feature never fires without its parent]]"]
independent-of: [algorithm, initialization, regime]
explains: ["[[Feature splitting and absorption]]"]
review: draft
---

Let feature 1 be the parent and feature 2 the child of a hierarchy, with directions $v_1$ and $v_2$, and let the two latents that track them have, for a degree of absorption $\delta \in [0, 1]$, the encoder rows and decoder columns

$$W_{\mathrm{enc},1} = v_1 - \delta v_2, \qquad W_{\mathrm{enc},2} = v_2, \qquad W_{\mathrm{dec},1} = v_1, \qquad W_{\mathrm{dec},2} = v_2 + \delta v_1,$$

with the biases set to zero. Then for every $\delta$ the reconstruction of an activation that consists of $v_1$ or of both $v_1$ and $v_2$ is exact; the child alone is excluded by the hierarchy. The expected $\ell_1$ loss of the two latents is $q_{11}(2 - \delta) + q_{10}$, whose derivative in $\delta$ is $-q_{11}$. If $q_{11} > 0$, the total loss of the two latents therefore falls as $\delta$ rises, and the absorbing solution has the lower loss.

```quote
Given the specified $\delta$-absorption mechanism for an SAE handling two hierarchical features $f_{1},f_{2}$ (where $f_{2}\subset f_{1}$): [...] Perfect reconstruction of inputs composed of $f_{1}$ and $f_{2}$ is maintained irrespective of the degree of absorption $\delta$. Thus, $\mathcal{L}_{\text{rec}}^{(1,2)}$ is unaffected by $\delta$. [...] The sparsity loss component $\mathcal{L}_{\text{sp}}^{(1,2)}$ associated with these features is $p_{11}(2-\delta)+p_{10}$. [...] If $p_{11}>0$, the total loss $\mathcal{L}$ (focusing on the components related to $f_{1},f_{2}$) decreases as $\delta$ increases because $\mathcal{L}_{\text{rec}}^{(1,2)}$ is constant (zero) and $\mathcal{L}_{\text{sp}}^{(1,2)}$ decreases.
```

> [!notation]
> - $\delta$ — the degree of absorption, from 0 for none to 1 for full absorption.

## Proof

The proof is the source's, in its Appendix A.2. The four cases are the four possible activations.

- For $a = v_1$, the latents are $z_1 = (v_1 - \delta v_2)^\top v_1 = 1$ and $z_2 = v_2^\top v_1 = 0$, so the reconstruction is $v_1$.
- For $a = v_1 + v_2$, the latents are $z_1 = 1 - \delta$ and $z_2 = 1$, so the reconstruction is $(1-\delta)v_1 + (v_2 + \delta v_1) = v_1 + v_2$.
- For $a = 0$, both latents are zero and the reconstruction is zero.
- For $a = v_2$, which the hierarchy excludes, the argument does not apply; the source leaves this case out by [[A child feature never fires without its parent]].

The orthogonality of the directions is [[Mutually orthogonal features of unit norm]], and it is what makes each inner product above either one or zero. The expected sparsity loss follows by weighting $|z_1| + |z_2|$ in the three cases by $q_{11}$, $q_{10}$ and $q_{00}$: it is $q_{11}(2-\delta) + q_{10}$, and its derivative in $\delta$ is $-q_{11}$. The reconstruction loss is zero for every $\delta$, so the total loss is the sparsity loss plus a constant, and it falls in $\delta$ whenever the child fires with the parent with positive probability.

## Remarks

The proposition is about the loss of the two latents at the parameterization above, not about the minimizer of the sparse autoencoder's training problem: it shows that increasing $\delta$ lowers the loss along that one-parameter family, and the source concludes that an optimization process will favour increasing $\delta$ towards 1, assuming the autoencoder learns or is constrained to these forms. It does not show that gradient descent reaches $\delta = 1$.

The source writes the parent and child directions as `f_1` and `f_2`, the probabilities as `p_{11}` and `p_{10}`, and the encoder and decoder as `W_e` and `W_d`; this page writes $v_1$, $v_2$, $q_{11}$, $q_{10}$, $W_{\mathrm{enc}}$ and $W_{\mathrm{dec}}$, as the notes it assumes do. The statement holds for any number of features, any dimension and any optimizer, which is why the regime, the algorithm and the initialization are listed as parts it does not depend on.
