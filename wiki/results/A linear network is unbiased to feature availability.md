---
type: result
summary: In a linear network the sensitivity of the kernel regression predictor to the amplification of the two features never distinguishes them, for every order of derivative and every pair of amplifications.
rigor: proved
kind: theorem
provenance: published
source: "[[herrmann2024foundations]]"
locator: "Theorem 3"
assumes: ["[[A wide ReLU network in the kernel regime with a small feature covariance]]", "[[Two Gaussian mixture features with independent amplification]]"]
models: ["[[Two-layer network]]"]
independent-of: [target, initialization, objective, algorithm]
shows: ["[[Shortcut learning]]"]
uses: ["[[Neural tangent kernel regression predictor (definition)]]", "[[Availability of a feature (definition)]]"]
excludes: []
review: draft
---

In a linear network, the difference $|\zeta_1| - |\zeta_2|$ of the sensitivities of the [[Neural tangent kernel regression predictor (definition)]] to the availability of the two features is always zero, for every order $\ell \ge 1$ of derivative and every choice of the amplifications $a_1$ and $a_2$. The predictor of a linear network is therefore unbiased to feature availability: it does not rely more on the more available feature than on the less available one. This is the source's account of why the linear models of its experiments show little [[Shortcut bias (definition)]].

```quote
In a linear network, $|\zeta_{1}|-|\zeta_{2}|$ is always zero for any choice of $m\geq 1$ and regardless of the values of $a_{1}$ and $a_{2}$.
```

> [!notation]
> - $\zeta_i$ — the sensitivity of the alignment between the network's predictor and the target to the availability of feature $i$: the $\ell$-th derivative of the alignment with respect to an extra diagonal scaling $\varsigma_i$ of the feature's embedding, evaluated at $\varsigma_1 = \varsigma_2 = 1$; the scaling matrix $\operatorname{diag}(\varsigma_1, \varsigma_2)$ is applied on top of $\boldsymbol{A}$, so at $\varsigma_1 = \varsigma_2 = 1$ the amplifications $a_1, a_2$ are free parameters of the result, not the point of evaluation. The sensitivity reads the amplification as the interpretable meaning of the scaling.
> - $a_i$ — the amplification of feature $i$ in the two-dimensional latent space; the same as $\alpha_i$ of the generative framework.
> - $\varsigma_i$ — the extra diagonal scaling of the embedding of feature $i$ that the sensitivity differentiates; $\varsigma_1 = \varsigma_2 = 1$ is the unmodified embedding. The wiki reserves $b$ for a bias vector and $s$ is the covariance scale of [[A wide ReLU network in the kernel regime with a small feature covariance]], so this note reads the source's scaling symbol as $\varsigma_i$; the source writes the alignment as a function of that scaling, in its own symbol.
> - $\mathrm{ord}$ — the order of the derivative, written $\ell$ in the prose of this note: the source writes $m$, which the wiki reserves for a width, and $\ell$ for the loss on one example.
> - $\boldsymbol{A}$ — the diagonal matrix of the two-dimensional latent space whose diagonal entries are the amplifications $a_1, a_2$.

## Proof

In the source, Appendix H.1 (Theorem 5): expand the kernel regression predictor in the eigenfunctions of the linear kernel, which has a single non-zero eigenvalue (Theorem 1), and compute the derivatives of the alignment directly.

## Remarks

- The theorem is about the kernel regression predictor of the wide-network limit, not about a trained finite network: the source's empirical linear models are MLPs trained with a linear activation, and their small bias is consistent with the theorem but is not what the theorem proves.
- The statement is about the absence of a bias: it says the linear predictor has no availability bias, which is what makes the ReLU result of [[A one-hidden-layer ReLU network is biased toward the more available feature]] a statement about what nonlinearity adds.
- The source states the bias through the sign of $(|\zeta_1| - |\zeta_2|)(a_1 - a_2)$: $+1$ for a bias toward the more available feature, $-1$ toward the less available one, and $0$ when the sensitivities never distinguish the features. The theorem is the case in which this sign is zero for every $a$.