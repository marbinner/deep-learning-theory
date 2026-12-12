---
type: result
summary: A vanilla staircase of any degree is learnable to any accuracy from a sample size linear in the input dimension by batch SGD in the mean-field regime, for any activation whose derivatives at zero do not vanish up to the degree.
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2022merged]]"
locator: "Theorem 10; Definition 4"
models: ["[[Two-layer network]]"]
assumes: ["[[Uniform Boolean inputs]]", "[[Additive label noise with mean zero]]", "[[Staircase function (definition)]]", "[[Activation with non-vanishing derivatives at zero]]", "[[Bounded symmetric initialization independent of the dimension]]", "[[One pass over the data in minibatches]]", "[[Squared loss]]", "[[Mean-field scaling]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the inputs be uniform on $\{-1, +1\}^d$ and let the target be a vanilla staircase,
$$f^\star(x) = \beta_1 z_1 + \beta_2 z_1 z_2 + \cdots + \beta_P z_1 \cdots z_P,$$
where $z_1, \dots, z_P$ are the $P$ coordinates of the input that the target depends on and every $\beta_k$ is non-zero. Let each label be $y = f^\star(x) + \varepsilon$, where the noise $\varepsilon$ is independent of the input and of the other examples, has mean zero, and is bounded, so that the response is bounded as condition A1 of the source requires. Let a [[Two-layer network (definition)|two-layer network]] be trained by batch SGD on the [[Squared loss|squared loss]] with fresh minibatches, in the mean-field regime. Then for any accuracy and large enough $d$ there are hyperparameters and a [[Bounded symmetric initialization independent of the dimension|bounded symmetric initialization]] for which $O(d)$ samples and a width up to $\mathrm{e}^d$ suffice to reach test error at most the accuracy with probability at least $9/10$, uniformly over the choice of the $P$ relevant coordinates, for any activation satisfying [[Activation with non-vanishing derivatives at zero]]. This is **strong $O(d)$-SGD-learnability** in the sense of the source's Definition 4.

```quote
Let $h_{*}$ be of the form $h_{*}({\bm{z}})=\alpha_{1}z_{1}+\alpha_{2}z_{1}z_{2}+\ldots+\alpha_{P}z_{1}z_{2}\cdots z_{P}$ where $\alpha_{i}\neq 0$ for $i\in[P]$. Then $h_{*}$ is strongly $O(d)$-SGD-learnable using any activation function $\sigma\in{\mathcal{C}}^{2^{P-1}+1}(\mathbb{R})$ with nonzero derivatives $\sigma^{(r)}(0)\neq 0$ for $r=0,\ldots,P$.
```

## Proof

The source proves the theorem in Appendix D, by the two-phase argument that underlies its sufficiency results. The first phase trains the first-layer weights towards the target's coordinates while the output weights are frozen, and the second phase fits the output weights by linear regression on the resulting features. For a vanilla staircase the first-phase trajectory is tracked to leading order in time, which gives a lower bound on the smallest eigenvalue of the kernel of the second phase and hence a rate at which its risk falls. The dimension-free dynamics of Theorem 6 then transfers the bound to batch SGD. The source's condition on the activation is what makes the leading-order expansion in time non-zero at every degree up to $P$.

## Remarks

- This is the case of the source's near-sufficiency theorem that needs no genericity: it holds for every vanilla staircase, not almost surely over a random choice of the coefficients, and the activation condition is different from the $(1+x)^L$ of Theorem 9, which also needs the genericity assumption.
- The coefficients must be non-zero. A vanilla staircase with a zero coefficient has a smaller support, and the theorem's statement does not cover it; whether the same conclusion holds for it is not stated.
- Strong $O(d)$-SGD-learnability is a property of the target and the regime, not of one run: it says that for every accuracy there exist hyperparameters, within the source's regularity conditions A0--A3, and an initialization for which $O(d)$ samples reach the accuracy with probability at least $9/10$, uniformly over the placement of the relevant coordinates. The hyperparameters may depend on the target and the accuracy.
- The result is about batch SGD with fresh minibatches, not online SGD on one example at a time, and about a two-layer network in the mean-field regime, not a deeper network.
- The source writes the target as `h_*`, the vector of relevant coordinates as `z`, the coefficients as `\alpha_i`, and the activation as `\sigma`; this note writes the target $f^\star$, the coefficients $\beta_k$, and the activation $\varphi$, in the wiki's notation.