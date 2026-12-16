---
type: assumption
axis: data
summary: "A prompt consists of input-output pairs that demonstrate one task, followed by a query input whose correct response is not in the prompt."
source: "[[todd2024function]]"
locator: "Section 2.2, Eq. (1)"
review: draft
---

A prompt for a task consists of $k$ input-output pairs $(x_i, y_i)$ that demonstrate the same mapping from input to output, followed by a query input whose correct response is not part of the prompt. The prompts analyzed are those on which the language model already ranks the correct response highest given the demonstrations.

```quote
For each task $t\in\mathcal{T}$ in our universe of ICL tasks $\mathcal{T}$ we have a data set $P_{t}$ of in-context prompts $p_{i}^{t}\in P_{t}$. Each prompt $p_{i}^{t}$ is a sequence of tokens with $N$ input-output exemplar pairs $(x,y)$ that demonstrate the same underlying task $t$ mapping between $x$ and $y$, and one query input $x_{iq}$ corresponding to a target (correct) response $y_{iq}$ that is not part of the prompt, that should be predicted by the LM if it generalizes correctly. We focus our analysis on successful ICL by including in $P_{t}$ only prompts $p_{i}^{t}$ where the prediction $f(p_{i}^{t})$ ranks the correct answer $y_{iq}$ highest.
```

## Remarks

The source writes the number of demonstration pairs as `N`; this note writes $k$, a count, because $n$ is the number of training examples in this wiki's notation. The source also builds uninformative prompts by replacing each demonstration's output with a shuffled label; those prompts keep the same input-output form and have no systematic relation between input and output. The assumption fixes the form of the data given to the model and says nothing about the model's architecture or training. The demonstration tasks used in the results are listed in the source's Section 3 and Appendix E.
