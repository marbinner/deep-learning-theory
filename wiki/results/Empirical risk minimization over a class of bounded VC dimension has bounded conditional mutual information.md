---
type: result
summary: For binary classification with a class of VC dimension v, there is a consistent empirical risk minimizer whose conditional mutual information is at most v times the logarithm of the sample size plus two.
rigor: proved
kind: theorem
provenance: published
source: "[[steinke2020reasoning]]"
locator: "Theorem 1.6"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Binary classification task]]", "[[Hypothesis class of VC dimension v]]", "[[Bounded loss on one example]]", "[[Consistent empirical risk minimization]]"]
independent-of: [initialization, regime]
about: ["[[Information-theoretic generalization bounds]]"]
uses: ["[[Input-output mutual information]]"]
review: draft
---

Let the training sample consist of $n$ examples drawn independently from a distribution ([[Training set drawn independently from the data distribution]]), let the task be [[binary classification task|binary classification]], let the hypothesis class have VC dimension $v$ ([[Hypothesis class of VC dimension v]]), and let the loss be the 0--1 loss, which takes values in $[0, 1]$ ([[Bounded loss on one example]], with $C = 1$). Then there is a [[consistent empirical risk minimization|consistent empirical risk minimizer]] $A$ for the 0--1 loss whose conditional mutual information satisfies

$$\mathrm{I}(f; J \mid \tilde S) \le v \log n + 2 ,$$

where $f$ is the hypothesis $A$ returns on the training sample, $\tilde S$ is a supersample of $2n$ examples drawn independently from the distribution, and $J$ is the choice of the training half.

```quote
Let $\mathcal{Z}=\mathcal{X}\times\{0,1\}$ and let $\mathcal{W}=\{h:\mathcal{X}\rightarrow\{0,1\}\}$ be a hypothesis class with VC dimension $d$. Then, there exists an empirical risk minimizer $A:\mathcal{Z}^{n}\rightarrow\mathcal{W}$ for the 0-1 loss such that ${\mathsf{CMI}\mathopen{}\mathclose{{\left(A}}\right)}\leq d\log n+2$.
```

> [!notation]
> - $\tilde S$ — the supersample: $2n$ examples drawn independently from the data distribution, of which the training sample is one half.
> - $J$ — the vector of choices: entry $i$ says which of the two examples of row $i$ of the supersample is the $i$-th training example.

## Proof

In the source, in its Section 4.3. The proof bounds the conditional information by the entropy of the output given the supersample, which is at most the logarithm of the number of ways the algorithm can label the supersample, and bounds that number through the VC dimension and the consistency property by Sauer's lemma.

## Remarks

- The source writes the VC dimension as `d` and the conditional mutual information as `\mathsf{CMI}(A)`; here they are $v$ and $\mathrm{I}(f; J \mid \tilde S)$, because $d$ is the input dimension throughout the wiki.
- The theorem is an existence statement: it says that one empirical risk minimizer has the bound, not that every one does. The source notes that an algorithm which chooses among several minimizers can encode information about the sample in the choice, and that the consistency property of [[Consistent empirical risk minimization]] rules that out.
- The source states the theorem for its distribution-free conditional information, the supremum over supersamples, which is what its quote writes; the statement above is the weaker form for a supersample drawn from the distribution, and the supremum bounds every supersample at once.
- The source remarks that the bound is tight up to the logarithm of the sample size, and that removing that logarithm is left as a conjecture about approximate empirical risk minimizers.
