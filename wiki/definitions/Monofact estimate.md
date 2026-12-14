---
type: definition
kind: quantity
summary: The fraction of the training documents whose factoid appears exactly once in the training data.
source: "[[kalai2024calibrated]]"
locator: "Eq. (5), and Section 1 for the construction"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the training data be $n$ documents, each carrying at most one [[Hallucination|factoid]], and leave out the empty factoid. The **monofact estimate** is the fraction of the training documents whose factoid appears exactly once in the training data:

$$\widehat{\mathrm{MF}} := \frac{\bigl|\bigl\{ z \in \mathcal{Z} \setminus \{\bot\} : z \text{ is the factoid of exactly one training document} \bigr\}\bigr|}{n} .$$

It estimates the missing facts rate: the fraction of future facts, drawn from the fact distribution, that the training data did not contain.

```quote
The Good-Turing estimate of the missing mass (Good, 1953) is the fraction of samples (in our case facts) that appear exactly once in the training data. In our context, we call this the MonoFacts estimator, $$\widehat{MF}:=\frac{\text{Number of facts appearing exactly once in training data}}{n}.$$ The Good-Turing estimator was shown to be within $|p(U)-\widehat{MF}|=\tilde{O}(\sqrt{1/n})$ of the missing mass, with high probability (McAllester and Schapire, 2000; McAllester and Ortiz, 2003), for any distribution $p$.
```

> [!notation]
> - $\widehat{\mathrm{MF}}$ — the monofact estimate of the training data: the fraction of the training documents whose factoid appears exactly once.

## Remarks

- The source calls it the MonoFacts estimator, after Good's estimate of the missing mass, and shows in its Appendix A that the missing facts rate and the estimate differ by a term of order one over the square root of the number of documents, with probability at least one minus a chosen failure probability, for any fact distribution.
- The estimate depends on the training data alone. A type of fact whose instances tend to occur once in the training data has a high monofact estimate, and one whose instances tend to be described many times has a low one.
- The source excludes the empty factoid $\bot$ from the count, so a document that carries no factoid does not enter the estimate.
