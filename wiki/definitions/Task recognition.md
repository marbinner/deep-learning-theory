---
type: definition
kind: property
summary: A model performs task recognition when its prediction for a query input uses only the input distribution and the set of labels in the demonstrations, not their pairings, and applies a task prior from pretraining.
source: "[[pan2023what]]"
locator: "Section 2"
review: draft
---

Let a prompt contain $k$ input-label demonstrations $(x_1, y_1), \dots, (x_k, y_k)$ from the input space to the label space, followed by a query input $x_{\text{query}}$, whose label is $y_{\text{query}}$. A model with parameters $\theta$ performs **task recognition** when its prediction for the query label depends only on the inputs and the set of labels in the demonstrations, not on which input is paired with which label:

$$p_\theta\left(y_{\text{query}} \mid x_{\text{query}}, \{x_i, y_i\}_{i=1}^{k}\right) = p_\theta\left(y_{\text{query}} \mid x_{\text{query}}, \{x_i\}_{i=1}^{k}, \{y_i\}_{i=1}^{k}\right).$$

The model recognizes a mapping suggested by the input distribution and the label set, then applies the prior over tasks acquired during pretraining to it.

```quote
Task recognition (TR) represents models’ ability to recognize the mapping $f$ purely by observing
the input distribution $\{x_{i}\}_{i=1}^{K}$ and the label distribution $\{y_{i}\}_{i=1}^{K}$, without the provided $(x_{i},y_{i})$ pairs.
The LLM then applies its pre-trained priors to the recognized $f$.
Formally, when only TR is enabled,

$\displaystyle p_{\theta}(y\mid x_{\text{test}},\{x_{i},y_{i}\}_{i=1}^{K})$

$\displaystyle=$
$\displaystyle p_{\theta}(y\mid x_{\text{test}},\{x_{i}\}_{i=1}^{K},\{y_{i}\}_{i=1}^{K}),$

which suggests TR does not rely on the pair information. For example, an input distribution of movie reviews and a label distribution of “The sentiment is positive/negative” can be easily recognized as a sentiment classification task due to their prevalence during pre-training, and LLMs can make reasonable predictions without explicitly “learning” the task via ground-truth demonstrations.
This leads to observations that the model can still perform well even when we provide wrong input-label mappings, e.g., “The movie is great. The sentiment is negative” Min et al. (2022).
```

> [!notation]
> - $x_{\text{query}}$ — the query input of the prompt.
> - $y_{\text{query}}$ — the label of the query input.

## Remarks

- The source writes the query input as `x_{\text{test}}` and the model as $p_\theta$; this note writes $x_{\text{query}}$ and $y_{\text{query}}$.
- The definition is the source's operational split: a model that predicts without the input-label pairings can still use the input distribution, the label set and the format of the demonstrations. Task recognition does not say that the predicted mapping was seen verbatim in pretraining, only that its prediction does not depend on the pairings.
- The opposite property is [[Task learning]].
