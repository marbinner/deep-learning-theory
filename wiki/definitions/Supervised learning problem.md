---
type: definition
kind: object
summary: An input space, a label space, an unknown joint distribution over them, and a training sample of independent draws from it.
axis: [data, target]
source: "[[vonluxburg2008statistical]]"
locator: "Section 2.2, The formal setup"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A **supervised learning problem** consists of an input space $\mathcal{X}$, a label space $\mathcal{Y}$, an unknown probability distribution $\mathcal{D}$ over $\mathcal{X}\times\mathcal{Y}$, and a training sample $S = ((x_1, y_1), \dots, (x_n, y_n))$ whose $n$ examples are drawn independently from $\mathcal{D}$. A learning algorithm receives $S$ and returns a function $f \colon \mathcal{X} \to \mathcal{Y}$; the aim is that its risk be as small as possible, or as close as possible to the risk of the Bayes classifier.

```quote
we do not make specific assumptions on the spaces $\mathcal{X}$ or $\mathcal{Y}$, but we do make an assumption on the mechanism which generates those training points. Namely, we assume that there exists a joint probability distribution $P$ on $\mathcal{X}\times\mathcal{Y}$, and the training examples $(X_{i},Y_{i})$ are sampled independently from this distribution $P$. This type of sampling is often denoted as iid sampling (independent and identically distributed).
```

## Remarks

- The source writes the joint distribution as `P`; here it is $\mathcal{D}$, the symbol the wiki uses for the distribution of the data. The source's `(X_i, Y_i)` are $x_i$ and $y_i$ here, because inputs are lower-case and the sample is $S$.
- The labels are not assumed to be a deterministic function of the input. The survey gives label noise, in which a label is wrong, and overlapping classes, in which two inputs with the same features can carry different labels, as the two reasons why the conditional distribution of the label given the input can be non-degenerate.
- The distribution is fixed and unknown to the learner, and the examples carry no order: the survey states that the standard framework has no time parameter and no particular ordering of the training examples.
- This note fixes both the distribution of the inputs and the way the labels arise, which is why its `axis` names the `data` and the `target` together. A result that holds in this setup names this note in `assumes`; a result that assumes more about the inputs or the labels names a further condition on that part.
- The survey introduces the Bayes classifier in Section 2.2 and calls it "the best classifier which exists at all"; its standard problem asks for a function whose risk is as close as possible to its risk. The survey does not state that the Bayes classifier attains the smallest risk over all functions.
