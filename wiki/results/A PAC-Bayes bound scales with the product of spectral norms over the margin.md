---
type: result
summary: For a depth-L ReLU network, the classification error is at most the empirical margin risk plus a PAC-Bayes term in the product of the spectral norms and the Frobenius norms, over the margin and the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[neyshabur2018pacbayes]]"
locator: "Theorem 1"
assumes: ["[[Inputs in a ball of bounded norm]]"]
independent-of: [target, initialization, regime]
quantity: ["[[Classification error]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Norm-based generalization bounds]]"]
review: draft
---

Let $f$ be a depth-$L$ feedforward network with ReLU activations and weight matrices $W^{(1)}, \ldots, W^{(L)}$, whose inputs have Euclidean norm at most $\varrho$ and whose output dimension is $k$, and let $m$ bound the number of units in each layer. Then for every margin $\nu > 0$ and every $\delta \in (0, 1)$, with probability at least $1 - \delta$ over a training set of $n$ examples drawn independently from any distribution over inputs of norm at most $\varrho$ and labels in $\{1, \ldots, k\}$, every choice of the weights satisfies

$$L_0(f) \le \hat L_\nu(f) + O\!\left(\sqrt{\frac{\varrho^2 L^2 m \log(Lm) \prod_{l=1}^{L} \lVert W^{(l)} \rVert_2^2 \sum_{l=1}^{L} \frac{\lVert W^{(l)} \rVert_{\mathrm{F}}^2}{\lVert W^{(l)} \rVert_2^2} + \log(Ln/\delta)}{\nu^2 n}}\right),$$

where $L_0(f)$ is the [[Classification error|classification error]] of $f$ and $\hat L_\nu(f)$ is the fraction of training examples on which the margin of $f$ is at most $\nu$. The bound holds for every choice of the weights, so it needs no condition on the objective or on the algorithm that finds them.

```quote
Theorem 1 (Generalization Bound) . For any $B,d,h>0$, let $f_{\mathbf{w}}:\mathcal{X}_{B,n}\rightarrow\mathbb{R}^{k}$ be a $d$-layer feedforward network with ReLU activations. Then, for any $\delta,\gamma>0$, with probability $\geq 1-\delta$ over a training set of size $m$, for any $\mathbf{w}$, we have: [...] $L_{0}(f_{\mathbf{w}})\leq\widehat{L}_{\gamma}(f_{\mathbf{w}})+\mathcal{O}\left(\sqrt{\frac{B^{2}d^{2}h\ln(dh)\Pi_{i=1}^{d}\left\lVert{W_{i}}\right\rVert_{2}^{2}\sum_{i=1}^{d}\frac{\left\lVert{W_{i}}\right\rVert_{F}^{2}}{\left\lVert{W_{i}}\right\rVert_{2}^{2}}+\ln\frac{dm}{\delta}}{\gamma^{2}m}}\right).$
```

> [!notation]
> - $\varrho$ — the radius of the Euclidean ball that contains the inputs: every input has norm at most $\varrho$. The source writes `$B$` for it.
> - $\nu$ — the margin: the gap between the score of the correct class and the largest other score. The source writes `$\gamma$` for it.
> - $\delta$ — the probability with which the bound may fail.
> - $\mathrm{F}$ — the subscript that marks the Frobenius norm of a matrix.
> - $U^{(l)}$ — the perturbation of the weight matrix $W^{(l)}$ in the proof of the perturbation bound.
> - $L_0(f)$ — the classification error of $f$: the probability that $f$ gives a new example the wrong label.
> - $\hat L_\nu(f)$ — the empirical margin risk of $f$: the fraction of training examples whose margin is at most $\nu$.

## Proof

In the source, the bound is proved by combining a PAC-Bayes margin bound (Lemma 1) with a perturbation bound (Lemma 2): perturbing each weight matrix by a matrix $U^{(l)}$ of spectral norm at most a $1/L$ fraction of the spectral norm of $W^{(l)}$ changes the output by at most $\mathrm{e} \varrho \left(\prod_l \lVert W^{(l)} \rVert_2\right) \sum_l \lVert U^{(l)} \rVert_2 / \lVert W^{(l)} \rVert_2$, and a Gaussian prior and perturbation chosen from that bound give the displayed term.

## Remarks

- The source writes `$d$` for the depth, `$h$` for the bound on the number of units in a layer, `$m$` for the number of samples and `$n$` for the input dimension; this note writes $L$, $m$, $n$ and $d$ for them, as the wiki does.
- The theorem is stated with an asymptotic $O(\cdot)$ and ignores constant factors; the source gives the constants of the Gaussian prior and perturbation in the proof.
- The bound carries a multiplicative dependence on the width $m$ through the Frobenius norms. The paper says that the later $(2,1)$-norm bound of [[bartlett2017spectrally]] is strictly better than this Frobenius-norm bound; [[bartlett2017spectrally]] says that this PAC-Bayes bound never improves on its Theorem 1.1 and can be derived from it, and the paper compares the two in Section 3, where each is better in a different regime of sparsity.
- The inputs are restricted to the Euclidean ball of radius $\varrho$, which is the condition [[Inputs in a ball of bounded norm]]; within that ball the bound holds for every distribution, and its constants depend on $\varrho$.
- The objective and the algorithm are left out, a gap in the note and no claim: the theorem bounds the error of every network with given weights, not of one returned by a training procedure.
