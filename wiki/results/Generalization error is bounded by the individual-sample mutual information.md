---
type: result
summary: With independent examples and a sub-Gaussian loss, the expected generalization gap is at most the average over the training examples of the square root of twice the information each example carries about the returned hypothesis.
rigor: proved
kind: theorem
provenance: published
source: "[[bu2020tightening]]"
locator: "Theorem 2 and Proposition 1"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Sub-Gaussian loss for every hypothesis]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
quantity: ["[[Generalization gap (definition)]]"]
uses: ["[[Generalization gap (definition)]]", "[[Input-output mutual information]]"]
review: draft
---

Let the training sample $S = (Z_1, \dots, Z_n)$ consist of $n$ examples drawn independently from a distribution $\mathcal{D}$ ([[Training set drawn independently from the data distribution]]), and let the loss on one example be $\kappa$-sub-Gaussian for every hypothesis ([[Sub-Gaussian loss for every hypothesis]]). Then every learning algorithm, randomized or deterministic, satisfies

$$\bigl| \mathbb{E}\bigl[\operatorname{gap}(f)\bigr] \bigr| \le \frac{1}{n} \sum_{i=1}^{n} \sqrt{2\kappa^2 \, \mathrm{I}(f; Z_i)} ,$$

where $f$ is the hypothesis the algorithm returns on $S$ and $\mathrm{I}(f; Z_i)$ is the mutual information between that hypothesis and the $i$-th training example.

```quote
Suppose $\ell(\widetilde{W},\widetilde{Z})$ satisfies $\Lambda_{\ell(\widetilde{W},\widetilde{Z})}(\lambda)\leq\psi_{+}(\lambda)$ for $\lambda\in[0,b_{+})$, and $\Lambda_{\ell(\widetilde{W},\widetilde{Z})}(\lambda)\leq\psi_{-}(-\lambda)$ for $\lambda\in(b_{-},0]$ under $P_{\widetilde{Z},\widetilde{W}}=\mu\otimes P_{W}$, where $0<b_{+}\leq\infty$ and $-\infty\leq b_{-}<0$. Then, [...] $\mathrm{gen}(\mu,P_{W|S})\leq\frac{1}{n}\sum_{i=1}^{n}\psi^{*-1}_{-}\big(I(W;Z_{i})\big)$ [...] Suppose that $\ell(w,Z)$ is $R$-sub-Gaussian under $Z\sim\mu$ for all $w\in\mathcal{W}$, then [...] $\big|\mathrm{gen}(\mu,P_{W|S})\big|\leq\frac{1}{n}\sum_{i=1}^{n}\sqrt{2R^{2}I(W;Z_{i})}$.
```

## Proof

In the source. The generalization gap is written as the average over the examples of the difference between the loss of the hypothesis on an independent example and its loss on the example, and a decoupling estimate (the source's Theorem 1) is applied to each term; with a sub-Gaussian loss its inverse Legendre transform is the square root, which gives the form above.

## Remarks

- The source writes the hypothesis `W`, the example `Z_i`, the loss `\ell(w,Z)` and the parameter `R`; here they are $f$, $Z_i$, $\ell(f, Z)$ and $\kappa$, and the generalization error `\mathrm{gen}` is the expected [[Generalization gap (definition)|generalization gap]].
- The source also proves the bound under a different condition, a bound on the cumulant generating function of the loss at an independent pair of hypothesis and example, in its Theorem 1 and Theorem 2; the paper notes that the sub-Gaussian condition above is not stronger than this one (its Remark 1). The sub-Gaussian form above is its Proposition 1, first part.
- The average is of the square roots, not the square root of the average; [[The individual-sample bound is at least as tight as the input-output bound]] shows that this is never larger than the bound of [[Generalization error is bounded by the input-output mutual information]].
