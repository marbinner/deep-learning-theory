---
type: result
kind: theorem
rigor: proved
provenance: published
summary: Once the first layers of the quadratic DenseNet reach the target error, every lower layer's features are close to the target network's up to a unitary transformation.
source: "[[allen2020backward]]"
locator: "Theorem 2; Corollary E.3"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Hierarchical target network]]", "[[Quadratic DenseNet]]", "[[Zero initialization of the trainable matrices]]", "[[Squared loss]]", "[[Distillation regularizer between the two copies of each layer]]", "[[Layerwise-pretrained SGD]]", "[[Depth grows slower than log log of the dimension]]", "[[The prefix of the learner reaches the target error]]"]
shows: ["[[Backward feature correction]]"]
about: ["[[Hierarchical learning and backward feature correction]]", "[[Role of depth in feature learning]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the inputs be [[isotropic Gaussian covariates|isotropic Gaussian]] in $\mathbb{R}^d$, let the target be a [[hierarchical target network]] of depth $L = o(\log\log d)$ that meets the conditions of [[A deep quadratic network learns a hierarchical target in polynomial time|the polynomial-time result]], and let a [[quadratic DenseNet]] of the same depth be trained by [[layerwise-pretrained SGD]] on the [[squared loss]] plus the [[distillation regularizer between the two copies of each layer]], from the [[zero initialization of the trainable matrices]]. Suppose that at some time during training [[the prefix of the learner reaches the target error|the learner truncated after its first $l$ layers has population squared error at most $\varepsilon^2$]]. Then, in the setting of Theorem 1 and during the training process, for every $l' \le l$ there is a unitary matrix $U_{l'}$ such that

$$\mathbb{E}_{x \sim \mathcal{D}}\bigl[\alpha_{l'}^2 \, \lVert \psi^\star_{l'}(x) - U_{l'} \psi_{l'}(x) \rVert^2\bigr] \lesssim \alpha_{l+1}^2 + \varepsilon^2 ,$$

where $\alpha_{L+1} = 0$. The bound says that the learned feature of every layer up to $l$ is close to the target's feature up to a rotation, with an error that is set by the next layer's coefficient and by the target error.

```quote
In the setting of Theorem 1, during the training process, suppose the first $\ell$-layers of the learner network has achieved $\varepsilon$ generalization error,

$$\text{or in symbols,}\hskip 10.00002pt\textstyle\operatornamewithlimits{\mathbb{E}}\big[\big(G^{\star}(x)-\sum_{\ell^{\prime}\leq\ell}\alpha_{\ell^{\prime}}\mathbf{Sum}(F_{\ell^{\prime}}(x))\big)^{2}\big]\leq\varepsilon^{2}\kern 5.0pt,$$

(3.1)

then for every $\ell^{\prime}\leq\ell$,
there is unitary matrix $\mathbf{U}_{\ell^{\prime}}\in\mathbb{R}^{k_{\ell^{\prime}}\times k_{\ell^{\prime}}}$ such that (we write $\alpha_{L+1}=0$)

$$\operatornamewithlimits{\mathbb{E}}\left[\alpha_{\ell^{\prime}}^{2}\left\|S^{\star}_{\ell^{\prime}}(x)-\mathbf{U}_{\ell^{\prime}}S_{\ell^{\prime}}(x)\right\|^{2}\right]\lesssim(\alpha_{\ell+1}^{2}+\varepsilon^{2})\kern 5.0pt.$$
```

> [!notation]
> - $\psi_l$ — the hidden features of the learner network in layer $l$: a vector of the target's width $m_l$ at that layer (the source's $S_l(x)$); the pre-activation of the layer is a different, higher-dimensional vector.
> - $\psi^\star_l$ — the hidden features of the target network in layer $l$, a vector of the same width $m_l$.
> - $U_{l'}$ — the unitary matrix that aligns the learner's features in layer $l'$ with the target's.

## Proof

In the source, the statement is Theorem 2, which the paper presents as a highlight of Corollary E.3. The proof is the induction over layers in Appendix E: Lemma E.1 shows that if the training objective is at most $\varepsilon^2$ and the parameters satisfy its other conditions — the feature sizes bounded at every layer, the regularizer weights and the information gap at the values the lemma names — then every layer's features are close to the target's up to a unitary matrix, and Corollary E.3 part (d) gives the bound displayed above. Theorem 2 itself states the conclusion in the setting of Theorem 1 without repeating those conditions; the source's proof of Theorem 1 maintains them along the run — the feature-size bounds by self-regularization (Appendix C) — so the conclusion is about the parameters the training process reaches, not about every network with a small prefix error.

## Remarks

- The source's Remark 3.2 stresses that this is not a representation theorem: there may be networks with a small training error whose features are far from the target's. The conclusion is about the networks reached by the training process, and the induction uses that the parameters change by small steps.
- The error is governed by $\alpha_{l+1}$, the coefficient of the first layer above the trained prefix. Because the coefficients decrease with depth, the correction of a lower layer is small once the higher layers are trained; the source calls it local.
- The source writes the layer index as `ℓ`, the hidden features as `S`, and the unitary matrix in bold as `U`; this note writes $l$, $\psi_l$ and $U$.
