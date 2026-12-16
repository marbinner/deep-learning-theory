---
type: result
summary: "For Gaussian input marginals and squared loss, a polynomial-time statistical query algorithm outputs a ReLU neuron with arbitrary bias whose loss is at most a constant times the best ReLU loss plus epsilon."
rigor: proved
kind: theorem
provenance: published
source: "[[guo2024agnostic]]"
locator: "Theorem 1.1"
assumes: ["[[Learning a single neuron (definition)]]", "[[Rectified linear activation of a single neuron]]", "[[Isotropic Gaussian covariates]]", "[[Agnostic labels]]", "[[Squared loss]]", "[[Statistical query algorithm (definition)]]"]
independent-of: [initialization, regime]
quantity: ["[[Population risk]]"]
about: ["[[Learning a single neuron]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

Let the input marginal be the standard Gaussian $\mathcal{N}(0, I_d)$ ([[Isotropic Gaussian covariates]]) and let the joint distribution of $(x, y)$ be arbitrary ([[Agnostic labels]]), with the [[Squared loss]] as objective. Consider a single ReLU neuron with arbitrary bias ([[Rectified linear activation of a single neuron]]),

$$f_{w,c}(x) = \max(0, w^\top x + c), \qquad w \in \mathbb{R}^d, \quad c \in \mathbb{R}.$$

For $w_{\max} > 0$, write

$$\mathsf{OPT} = \inf_{\substack{w \in \mathbb{R}^d,\; c \in \mathbb{R} \\ \lVert w \rVert \le w_{\max}}} \frac{1}{2}\mathbb{E}_{(x,y)\sim\mathcal{D}}\big[(y - \max(0, w^\top x + c))^2\big].$$

There is an absolute constant $\alpha > 0$ such that for every $w_{\max} > 0$ there is a [[Statistical query algorithm (definition)|statistical query algorithm]] (Algorithm 1 of the source) using time and samples polynomial in $d$, $1/\varepsilon$, $1/\delta$ and $w_{\max}$ which, with probability at least $1 - \delta$, outputs parameters $\hat w \in \mathbb{R}^d$, $\hat c \in \mathbb{R}$ such that

$$R(\hat w, \hat c) \le \alpha\,\mathsf{OPT} + \varepsilon, \qquad R(w,c) = \frac{1}{2}\mathbb{E}_{(x,y)\sim\mathcal{D}}\big[(y - \max(0, w^\top x + c))^2\big].$$

```quote
Theorem 1.1 (SQ algorithm that gets $O(\mathrm{OPT})$, informal) .
There exists a constant $\alpha$, such that for all $W>0$ the following holds. Let $\mathcal{D}$ be the joint distribution of $(x,y)\in\mathbb{R}^{d}\times\mathbb{R}$, where the $x$-marginal is $\mathcal{N}(0,I_{d})$. Algorithm 1 uses $\mathrm{poly}(d,\frac{1}{\varepsilon},\frac{1}{\delta},W)$ time and samples from $\mathcal{D}$, and with probability at least $1-\delta$, outputs parameters $\hat{w}\in\mathbb{R}^{d},\hat{b}\in\mathbb{R}$, such that:

$$L(\hat{w},\hat{b})\leq\alpha\cdot\inf_{\begin{subarray}{c}w\in\mathbb{R}^{d},b\in\mathbb{R}:\\ \lVert w\rVert_{2}\leq W\end{subarray}}L(w,b)+\varepsilon.$$
```

> [!notation]
> - $w_{\max}$ — the upper bound on the norm of the weight vector of the best-fit ReLU neuron.
> - $\mathsf{OPT}$ — the smallest squared risk over weight vectors of norm at most $w_{\max}$ and arbitrary bias.
> - $\hat w$, $\hat c$ — the weight vector and bias output by the algorithm.
> - $\alpha$ — the absolute constant approximation factor.
> - $\varepsilon$ — the additive accuracy parameter.
> - $\delta$ — the failure probability.

## Proof

In the source, Algorithm 1 is analyzed in Section 3 and Appendix F. It first runs a thresholded principal component analysis to find a coarse initializer aligned with the optimal direction, then a reweighted projected gradient descent stage that shifts the Gaussian measure along the current direction; Theorem 3.2 analyzes the reweighted stage, Theorem 3.8 the thresholded PCA stage, and Theorem F.1 combines them with a finite-sample statistical query simulation and grid search over normalization parameters. The proof is not reproduced here.

## Remarks

- The source writes the ReLU as $\sigma(\langle x,w\rangle + b)$ and the risk as $L(w,b)$; this note writes the activation as the ReLU, the bias as $c$ (since the wiki reserves $b$ for a layer's bias vector), and the risk as $R$.
- The source calls Theorem 1.1 informal in its heading; the exact finite-sample guarantee and the polynomial dependence on $w_{\max}$ are completed in Theorem F.1 of the appendix.
- The guarantee is a constant-factor approximation $\alpha\,\mathsf{OPT}+\varepsilon$ with $\alpha$ some absolute constant, not an arbitrary $(1+\eta)$-approximation, and the algorithm is proper: it outputs a ReLU neuron (allowing the zero function as a limit).
