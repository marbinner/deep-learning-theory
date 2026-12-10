---
type: result
summary: The error of a linear predictor on a new example is at most the fraction of the training examples whose margin is below the threshold, plus a term of order the square root of the squared norm of the inputs over the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[bartlett2017spectrally]]"
locator: "Section 3.1"
assumes: ["[[Binary labels in plus or minus one]]", "[[Linear predictor]]"]
independent-of: [initialization, algorithm, regime]
quantity: ["[[Classification error]]"]
about: ["[[Margin theory]]"]
uses: ["[[Margin (definition)]]", "[[Ramp loss]]"]
review: draft
---

Let the labels be $y_i \in \{-1, 1\}$, let $\mathcal{F}$ be a class of functions and let $\vartheta > 0$ be a threshold. With probability at least $1 - \delta$ over a sample of $n$ examples drawn from the same distribution as a new one, every $f \in \mathcal{F}$ satisfies

$$\mathbb{P}\bigl[\arg\max_{i} f(x)_i \ne y\bigr] \le \widehat{\mathcal{R}}_\vartheta(f) + 2 \operatorname{Rad}_n(\mathcal{G}_\vartheta) + 3\sqrt{\frac{\log(1/\delta)}{2n}} ,$$

where $\widehat{\mathcal{R}}_\vartheta(f)$ is the [[Ramp loss|ramp risk]] of $f$ at the threshold $\vartheta$ on the sample and $\mathcal{G}_\vartheta$ is the class of the ramp losses of the functions of the class at that threshold. This is the source's Lemma 3.1, stated for a general class of real-valued functions.

Specializing it to a [[Linear predictor|linear predictor]] $w^\top x$ with binary labels, in which the ramp loss is replaced by the indicator of a misclassification and the confidence term is dropped, gives the bound this note's title names: the probability that a new example is classified wrongly is at most the fraction of the training examples whose margin is below the threshold, plus the [[Rademacher complexity (definition)|Rademacher complexity]] of the class of margin functions. That specialization is the wiki's reading of the source's lemma, not a statement the source makes: the source states the lemma for a general class with the ramp loss and the confidence term, and gives no bound on the Rademacher complexity of the margin class of a linear predictor. The order of that complexity is a separate result: [[A group-norm bound controls the Rademacher complexity of a ReLU network class]] bounds it for the class of linear predictors of $\ell_{\mathsf{p}}$ norm at most one on inputs of norm at most $\varrho$, and at $\mathsf{p} = 2$ that bound is of order $\varrho \sqrt{d/n}$, so with $\varrho = 1$ the second term of the specialized bound is of order $\sqrt{d/n}$.

```quote
Given functions $\mathcal{F}$ with $\mathcal{F}\ni f\mathrel{\mathop{\ordinarycolon}}\mathbb{R}^{d}\to\mathbb{R}^{k}$ and any $\gamma>0$, define [...] Then, with probability at least $1-\delta$ over a sample $S$ of size $n$, every $f\in\mathcal{F}$ satisfies $$\textup{Pr}[\argmax_{i}f(x)_{i}\neq y]\leq\widehat{\mathcal{R}}_{\gamma}(f)+2\mathfrak{R}((\mathcal{F}_{\gamma})_{|S})+3\sqrt{\frac{\ln(1/\delta)}{2n}}.$$
```

> [!notation]
> - $\mathsf{p}$ — the exponent of the norm that bounds the weights of the linear predictors.
> - $\vartheta$ — the threshold of the bound: a positive number chosen by the reader, which the training margins are measured against. The source writes this threshold `$\gamma$`.
> - $\delta$ — the probability with which the bound may fail.
> - $\mathcal{G}_\vartheta$ — the class of the ramp losses of the functions of the class at the threshold $\vartheta$: one function per member of that class, the ramp loss of the negative of its margin operator. The source writes this class `$\mathcal{F}_{\gamma}$`.
> - $\widehat{\mathcal{R}}_\vartheta(f)$ — the empirical margin risk of the predictor on the sample; the source writes it `$\widehat{\mathcal{R}}_{\gamma}$`.
> - $\varrho$ — the bound on the norm of the inputs: every input has norm at most $\varrho$; the bound needs no other property of them.

## Proof

The source proves Lemma 3.1 as a direct consequence of standard tools in Rademacher complexity: the classification error of every $f \in \mathcal{F}$ is at most its empirical ramp risk plus twice the [[Rademacher complexity (definition)|Rademacher complexity]] of the class of ramp losses, plus a confidence term, with probability $1 - \delta$ over the sample. The bound is stated for a general class of real-valued functions; the source does not state it for a linear predictor, and in Section 3.4 it places the margin bound for linear classifiers in the history of the technique, citing Shawe-Taylor et al. (1998) for the first rigorous generalization bounds for them.

## Remarks

- The bound is about the error on a new example drawn from the same distribution as the sample, which is the [[Classification error]] of the classifier; it says nothing about the algorithm that produced the weight vector.
- The threshold is the reader's choice. At a small $\vartheta$ the first term counts only the examples that are badly wrong and the second term is the complexity of the whole class; at a large $\vartheta$ the first term grows and the second does not change, because the class does not depend on the threshold. The margin helps when the complexity term shrinks with the margin, which for a linear predictor at a fixed norm it does not, and which is what [[A spectral-norm bound controls the margin error of a network]] exploits for a network.
- The wiki holds no proof of the specialized inequality for a linear predictor from an opened source: [[bartlett2017spectrally]] cite Shawe-Taylor et al. (1998) for the first rigorous generalization bounds for large-margin linear classifiers and Bartlett (1996) for the large-margin analysis of two-layer networks, and neither paper has a paper note here. The source's Lemma 3.1, which this note states, is proved for a general class with the ramp loss and the confidence term; the linear specialization in the note's title is the wiki's reading of it.
- The bound of [[A spectral-norm bound controls the margin error of a network]] is the same inequality for a multiclass network output, with the ramp loss in place of the indicator and the spectral complexity of the weight matrices in place of the Rademacher complexity; the two differ in the measure of the class and not in the argument.