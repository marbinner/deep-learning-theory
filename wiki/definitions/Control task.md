---
type: definition
kind: object
summary: A task built for a linguistic task that gives every word type a fixed random output, so that a probe can solve it only by memorizing the type-to-output mapping.
axis: target
source: "[[hewitt2019designing]]"
locator: "Section 2.3"
review: draft
---

A **control task** is built for a linguistic task and shares its output space $\mathcal{Y}$. Each word type $v$ of the vocabulary $V$ is given, independently at random, a **control behavior** $C(v)$ that fixes the output of every token of that type, whatever its context. The output of a token is therefore a function of its word type alone. The ceiling on a probe's accuracy is the fraction of tokens in the evaluation set whose word types occur in the training set, plus chance accuracy on the other tokens, and to reach it the probe has to memorize the mapping $C$ of each word type.

```quote
To summarize, a control task is defined for a single linguistic task, and shares the linguistic task’s output space $\mathcal{Y}$.
To construct a control task, a control behavior $C(v)$ is sampled independently at random for each word type $v\in V$.
The control task is a function mapping $\mathbf{x}_{1:T}$ to a sequence of outputs $\mathbf{y}_{1:T}$ which is fully specified by the sequence of behaviors, $[C(x_{1}),...,C(x_{T})]$.

From this construction, we note that the ceiling on performance is the fraction of tokens in the evaluation set whose types occur in the training set (plus chance accuracy on all other tokens.)
Further, $C(v)$ must be memorized independently for each word type, and a probe taking vectors $h_{1:T}$ as input must identify for each $h_{i}$ its corresponding $x_{i}$, and output the element of $\mathcal{Y}$ specified by $C(x_{i})$.
```

> [!notation]
> - $v$ — a word type in the vocabulary.
> - $V$ — the vocabulary: the set of word types of the corpus.
> - $C(v)$ — the control behavior of word type $v$: the output given to every token of that type.

## Remarks

The control task is a condition on the target of a probing experiment: it fixes how the outputs that the probe is scored on arise. It is not a linguistic task, and a probe's accuracy on it measures the probe's capacity to memorize word types rather than anything about the representation.

The construction is defined for word-level properties; [[belinkov2022probing]] notes that it is less clear how to apply it to a sentence-level property.