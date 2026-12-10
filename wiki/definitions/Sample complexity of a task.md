---
type: definition
kind: quantity
summary: The smallest number of training examples at which the test error of a trained model falls below one tenth of the error of a random guess.
source: "[[cagnetta2023how]]"
locator: "Section II, Eq. (7)"
review: draft
---

Let $\varepsilon$ be the test error of a model trained on $n$ examples, the fraction of test points that it classifies wrongly, and let $\varepsilon_{\mathrm{rand}} = 1 - 1/C$ be the error of a guess drawn uniformly at random among the $C$ classes of a classification task. The **sample complexity** of the task for the model is the smallest number $n^\star$ of training examples at which the test error falls below $\varepsilon_{\mathrm{rand}}/10$.

> [!notation]
> - $\varepsilon$ — the test error: the fraction of test points that the trained model classifies wrongly.
> - $\varepsilon_{\mathrm{rand}}$ — the error of a random guess: $1 - 1/C$ for a task with $C$ classes.
> - $C$ — the number of classes.
> - $n^\star$ — the sample complexity: the smallest number of training examples at which the test error is below $\varepsilon_{\mathrm{rand}}/10$.

```quote
with $\epsilon_{\text{rand}}\,{=}\,1-n_{c}^{-1}$ denoting the error of a random guess of the label, is proportional to $P_{\text{max}}$. [...] Mathematically, we define the sample complexity $P^{*}$ as the smallest training set size $P$ such that the test error $\epsilon(P)$ is smaller than $\epsilon_{\text{rand}}/10$.
```

## Remarks

- The source writes `P` for the number of training examples, `P^*` for the sample complexity and `\epsilon` for the test error. This note writes $n$, $n^\star$ and $\varepsilon$, because $n$ is the number of samples in this wiki and $\varepsilon$ is its spelling of the letter.
- The definition fixes a threshold of one tenth of the error of a random guess. The test error of the deep networks of the source is sigmoidal in the number of examples (Section II), and the source does not say why it chose that value. It uses another threshold elsewhere, $0.7$ times the error of a random guess, for the two-layer networks (Section II, Figure 2). A statement that uses the quantity says which threshold it means when the source uses another.
- The quantity is measured in a setup: a task, a model, an optimizer and a stopping rule. Two statements about it are comparable only where those agree.
