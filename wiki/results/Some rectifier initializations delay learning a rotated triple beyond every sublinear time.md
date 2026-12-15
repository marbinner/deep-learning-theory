---
type: result
summary: "On a rotated triple, ReLU can have a fixed activation region in which every predictor has nonpositive population gain and training stays for more than any prescribed sublinear number of updates."
kind: theorem
rigor: proved
assumes: ["[[Candidate initializations for a rotated triple]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Take a ReLU start in [[Candidate initializations for a rotated triple]]. In the [[A trainable bias exposes an odd target at second order|population Hessian formula]] assume $D=0$ and $F$ positive definite. For every deterministic sequence of positive integers $T_n=o(n)$,

$$\mathbb P\left\{\Delta_t\le0\ \text{for every}\ 0\le t\le T_n\right\}\ \longrightarrow\ 1.$$

In particular the [[Time to a specified drop in population risk|first passage time]] exceeds $T_n$ with probability tending to one for **any** positive level sequence. For each $m\le d$ an open set of incoming weight matrices satisfies the hypotheses and has positive probability under Gaussian initialization.

> [!notation]
> - $F$, $D$ — second moment of the scaled activation vector and diagonal matrix of scaled label correlations with the initial activation derivatives.
> - $T_n$ — number of updates under consideration.

## Proof

**No signal in the initial activation region.** Write $G_j(x)$ for the indicator of a positive preactivation at the initial weights. The condition $D=0$ gives $\mathbb E[y G_j(x)]=0$. Under sign reversal, the conditional mean label times $x$ is even and $G_j(-x)=1-G_j(x)$. Therefore

$$\mathbb E[y G_j(x)x]=\tfrac12\mathbb E[yx]=0.$$

As long as signs stay fixed on the support, each scaled activation is $G_j(x)(w_j^\top x/\sqrt d+b_j)/\sqrt m$. It and every hidden derivative of it have zero label correlation in the population. Every output in this region thus has zero label correlation. The population risk drop from the zero predictor equals minus half the mean squared prediction.

**Time in the region.** Denote the hidden parameters by $U$, the readout vector by $a$ and the vector of scaled activations by $h_U(x)$. Fix a small closed ball around the starting hidden parameters with all signs unchanged. Let $\hat F_U$ and $\hat l_U$ be the sample averages of $h_U h_U^\top$ and $yh_U$. The readout update is

$$a\gets(I-\eta\hat F_U)a+\eta\hat l_U.$$

The step bound of [[Smooth rectifiers expose a rotated triple almost surely]] holds for both activations and gives $\eta\lambda_{\max}(F)<2$ here. Together with positive definiteness and continuity, it lets us choose the ball small enough and $0<q<1$ so that, with probability tending to one, $\lVert I-\eta\hat F_U\rVert\le q$ uniformly there. Uniform sample convergence follows by bounding each atom frequency error on finite support. The label correlations just shown to vanish, boundedness on the ball and these same frequency errors give

$$\sup_U\big(\lVert\hat l_U\rVert+\lVert\nabla_U\hat l_U\rVert\big)=O_{\mathbb P}(n^{-1/2}),\qquad
\sup_U\lVert\nabla_U\hat F_U\rVert=O(1).$$

Thus on events of arbitrarily high probability the readout norm stays below a fixed constant times $n^{-1/2}$ up to first exit, by summing the contraction from zero. The training loss up to an additive constant is $a^\top\hat F_Ua/2-a^\top\hat l_U$. Its hidden gradient therefore has norm at most a constant times $1/n$ before exit. The accumulated hidden motion through $T_n$ steps, or to the first exit if earlier, is at most a constant times $T_n/n$. This is less than the radius for large $n$, excluding an exit. The population calculation now gives the time bound.

**An open set.** Align each incoming weight with a distinct latent coordinate. Then each indicator depends on a single coordinate and has zero label correlation. The scaled activations are positive multiples of independent, nonconstant Bernoulli variables, whose second moment matrix is positive definite. These signs persist on an open neighborhood because the support is finite and the preactivations are strict. There $D$ stays zero and, on a smaller open neighborhood, $F$ stays positive definite. The Gaussian density is positive throughout that neighborhood. ∎

> [!notation]
> - $G_j$, $U$, $a$, $h_U$ — initial activation indicator, hidden parameters, readout and scaled activation vector.
> - $\hat F_U$, $\hat l_U$, $q$ — sample feature second moment, sample feature and label moment and contraction bound.

## Remarks

The claim gives no upper bound on the escape time. It also gives no estimate of how likely this open set is at a particular width. The activation signs may change on other starts.
