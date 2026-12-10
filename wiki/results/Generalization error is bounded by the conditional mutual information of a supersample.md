---
type: result
summary: With independent examples and a loss in a bounded interval, the expected generalization gap is bounded by the conditional mutual information between the returned hypothesis and the choice of the training half of a supersample.
rigor: proved
kind: theorem
provenance: published
source: "[[steinke2020reasoning]]"
locator: "Corollary 5.2, from Theorem 5.1"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Bounded loss on one example]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
quantity: ["[[Generalization gap (definition)]]"]
uses: ["[[Generalization gap (definition)]]", "[[Input-output mutual information]]"]
review: draft
---

Let the training sample consist of $n$ examples drawn independently from a distribution $\mathcal{D}$ ([[Training set drawn independently from the data distribution]]), and let the loss take values in $[0, 1]$ ([[Bounded loss on one example]], with $C = 1$). Draw a supersample of $2n$ examples $Z_{i,0}$ and $Z_{i,1}$ for $i = 1, \dots, n$, independently from $\mathcal{D}$, and independently a vector $J \in \{0,1\}^n$ of fair coins; the training sample is the collection of $Z_{i,J_i}$ over $i$. Then every learning algorithm, randomized or deterministic, satisfies

$$\bigl| \mathbb{E}\bigl[\operatorname{gap}(f)\bigr] \bigr| \le \sqrt{\frac{2}{n} \, \mathrm{I}(f; J \mid \tilde S)} ,$$

where $f$ is the hypothesis the algorithm returns on the training sample, $\tilde S$ is the supersample of all $2n$ examples, and $\mathrm{I}(f; J \mid \tilde S)$ is the mutual information between the hypothesis and the choice of the training half, given the supersample.

```quote
Let $\mathcal{D}$ be a distribution on $\mathcal{Z}$. Let $A:\mathcal{Z}^{n}\to\mathcal{W}$ be a randomized algorithm. Let $\ell:\mathcal{W}\times\mathcal{Z}\to[0,1]$ be an arbitrary function. Then [...] $\mathopen{}\mathclose{{\left|{\underset{Z\leftarrow\mathcal{D}^{n},A}{\mathbb{E}}\mathopen{}\mathclose{{\left[\ell(A(Z),Z)-\ell(A(Z),\mathcal{D})}}\right]}}}\right|$ $\displaystyle\leq\sqrt{\frac{2}{n}\cdot{\mathsf{CMI}_{\mathcal{D}}\mathopen{}\mathclose{{\left(A}}\right)}}$.
```

> [!notation]
> - $\tilde S$ — the supersample: $2n$ examples drawn independently from the data distribution, of which the training sample is one half.
> - $Z$ — one example: an input together with its label.
> - $J$ — the vector of choices: entry $i$ says which of the two examples of row $i$ of the supersample is the $i$-th training example.

## Proof

In the source, from Theorem 5.1, whose proof writes the expected gap as an expectation over the supersample and the choice, and applies the Donsker–Varadhan variational representation of the Kullback–Leibler divergence with Hoeffding's lemma for a loss in $[0,1]$; the infimum over the parameter of the variational representation is taken at the value that gives the square root.

## Remarks

- The source writes the algorithm `A`, its output `W` and the conditional mutual information `\mathsf{CMI}_{\mathcal{D}}(A)`; here they are the returned hypothesis $f$ and the information $\mathrm{I}(f; J \mid \tilde S)$, and the expected difference of losses is the expected [[Generalization gap (definition)|generalization gap]].
- The source states the corollary for a loss in $[0,1]$; a loss that takes values in an interval of length $C$ is divided by $C$, which multiplies both sides of the bound by $C$.
- The conditional mutual information is at most $n \log 2$ for every algorithm, since the choice has $n$ fair coins; the source presents this as the property that separates it from the input-output mutual information, which can easily be infinite, as it is for natural deterministic algorithms such as linear regression on continuous data.
- The bound holds for a deterministic algorithm as well as a randomized one, and it does not depend on the loss beyond the length of the interval: the source notes that the conditional mutual information is a property of the algorithm and the data distribution alone.
