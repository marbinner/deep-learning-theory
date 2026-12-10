---
type: result
summary: For a differentially label-private algorithm, the expected error exceeds the optimum by at least the singleton weight times their uncertainty minus the privacy terms; on a long-tailed mixture that cost does not vanish.
rigor: proved
kind: theorem
provenance: published
source: "[[feldman2020does]]"
locator: "Theorem 4.8"
assumes: ["[[Mixture of subpopulations with a frequency prior]]", "[[Differential label privacy (definition)]]"]
independent-of: ["target", "objective", "initialization", "regime"]
quantity: "[[Population risk]]"
about: ["[[Differential privacy and memorization]]"]
review: draft
---

Let the data come from a mixture of subpopulations with a frequency prior $\nu$, let the labels arise from a prior $\mathcal{P}$ over labellings, possibly with noise, and let $\mathcal{A}$ be an $(\varepsilon,\delta)$-differentially label-private prediction algorithm. Then the expected error of $\mathcal{A}$ exceeds the optimum by at least

$$\tau_1 \, \mathbb{E}\left[\sum_{i:\, x_i \text{ appears once in } S} \operatorname{conf}(S,i,\mathcal{P})\left(1 - \mathrm{e}^{\varepsilon}\bigl\lVert \mathcal{P}(x_i \mid S^{\setminus i})\bigr\rVert_\infty - \delta\right)\right],$$

where the expectation is over the frequency prior, the labelling prior and the sample; $\operatorname{conf}(S,i,\mathcal{P})$ is the confidence margin by which the observed label of the $i$-th example is the most likely one given the rest of the sample; and $\lVert \mathcal{P}(x_i \mid S^{\setminus i}) \rVert_\infty$ is the largest probability that the labelling prior gives to a label of $x_i$ given the other examples.

```quote
Let ${\mathcal{A}}$ be an $(\epsilon,\delta)$-differentially label-private prediction algorithm and let $\rho$ be an arbitrary distribution over $Y$. For a dataset $S=(x_{i},y_{i})_{i\in[n]}$, $i\in[n]$ and $y\in Y$, we have:

$$\mathop{\mathbf{Pr}}_{y\sim\rho,h\sim{\mathcal{A}}(S^{i\leftarrow y})}\left[h(x)=y\right]\leq e^{\epsilon}\cdot\|\rho\|_{\infty}+\delta.$$

In particular, in the setting of Thm. 2.4, for every distribution $D$ and labeling prior ${\mathcal{F}}$,

$$\mathop{\mathbf{E}}_{f\sim{\mathcal{F}},S\sim(D,\tilde{f})^{n}}\left[\mathtt{errn}_{S}({\mathcal{A}},1)\right]\geq\mathop{\mathbf{E}}_{f\sim{\mathcal{F}},S\sim(D,\tilde{f})^{n}}\left[\sum_{i\in[n],\ x_{i}\in X_{S\#1}}1-e^{\epsilon}\cdot\|{\mathcal{F}}(x_{i}|S^{\setminus i})\|_{\infty}-\delta\right].$$

and, consequently,

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}})\geq\mathtt{opt}(\pi,{\mathcal{F}})+\tau_{1}\cdot\mathop{\mathbf{E}}_{D\sim D_{\pi}^{X},f\sim{\mathcal{F}},S\sim(D,\tilde{f})^{n}}\left[\sum_{i\in[n],\ x_{i}\in X_{S\#1}}\mathtt{conf}(S,i,{\mathcal{F}})\left(1-e^{\epsilon}\cdot\|{\mathcal{F}}(x_{i}|S^{\setminus i})\|_{\infty}-\delta\right)\right].$$
```

> [!notation]
> - $\operatorname{conf}(S,i,\mathcal{P})$ — the confidence margin by which the observed label of the $i$-th example is the most likely one, given the rest of the sample and the labelling prior; it is zero when the observed label is not the most likely one.
> - $\tau_1$ — the expected frequency of a point given that it appears exactly once in the sample.
> - $\mathcal{P}$ — the distribution over labelling functions from which the labels are drawn.

## Proof

In the source, Section 4.3. By the definition of label privacy, changing the label of one example to $y$ raises the probability that the output predicts $y$ at a fixed input by at most a factor $\mathrm{e}^{\varepsilon}$ plus $\delta$. Averaging over the label prior bounds the probability of a correct prediction by $\mathrm{e}^{\varepsilon}$ times the largest prior probability of a label, plus $\delta$. Substituting that bound into the source's Theorem 2.4, which turns the probability of a mistake on a singleton into excess error, gives the displayed inequality.

## Remarks

- The privacy notion is weaker than [[Differential privacy (definition)|differential privacy]]: it protects one label through one prediction, not the whole output. The source says that differential privacy implies it, so the bound applies to differentially private algorithms as well.
- The source displays the confidence margin with `\min\{0, \dots\}` in its Eq. (5), while its proof uses it as a non-negative lower bound on the margin by which the observed label is the most likely one. The statement here takes the margin to be zero when the observed label is not the most likely one.
- The bound is a lower bound on the excess error, not a description of what every private algorithm does. It says that the part of the error due to the singleton examples cannot be removed by an algorithm that satisfies the privacy condition.
- On a long-tailed prior ([[Long-tailed subpopulation frequencies]]) the weight $\tau_1$ is of order $1/n$, and the expected number of singleton examples is a constant fraction of $n$, so the bound is a constant when the confidence margin and the privacy terms leave a positive fraction.
- The confidence margin can be zero, in which case the bound is vacuous for that example; the source says that with random classification noise of rate `1-\kappa` it is at least `\kappa` for singleton examples, so noisy labels must be memorized too.
- The source notes that the bound extends to subpopulations with $\ell$ observed examples through the group privacy property of differential privacy, at a privacy cost that grows with $\ell$.
- The statement is about an abstract finite domain and names no model system or architecture; its page records that under "Warnings that remain".
