---
type: definition
kind: property
summary: A model in-context learns a function class when, after a prompt of input-output examples and a query input, it predicts the query's label well without any change to its parameters.
source: "[[garg2022what]]"
locator: "Section 1, Eq. (1)"
review: draft
---

Let $\mathcal{F}$ be a class of functions from an input space $\mathcal{X}$ to a label space $\mathcal{Y}$, and let a model $M$ map a prompt to a prediction. A **prompt** $P$ consists of $k$ input-output pairs drawn from one function $f^\star \in \mathcal{F}$, followed by a query input:

$$P = \left(x_1, f^\star(x_1), \dots, x_k, f^\star(x_k), x_{\text{query}}\right).$$

The model $M$ **can in-context learn** $\mathcal{F}$ with respect to a distribution over prompts, for a loss $\ell$, when the average loss

$$\mathbb{E}_{P}\left[\ell\left(M(P), f^\star(x_{\text{query}})\right)\right]$$

is small, where the expectation is over the functions and the inputs of the prompt. The parameters $\theta$ of $M$ are fixed: they do not change when the model is given a prompt, and all of the adaptation happens in the forward pass.

> [!notation]
> - $P$ — a prompt: $k$ input-output pairs followed by a query input.
> - $M$ — the model, viewed as a map from a prompt to a prediction.
> - $x_{\text{query}}$ — the query input of a prompt: the input whose label is to be predicted.

## Remarks

- The definition is the one used by [[garg2022what]]. They call a model that satisfies it up to a small tolerance an in-context learner of $\mathcal{F}$, and note that the property belongs to the model alone, independently of how it was trained.
- [[brown2020language]] use the term for the inner loop of a meta-learning process: a language model is trained on a broad corpus and then adapts to a task from a prompt at inference time. Their usage does not require the prompt to come from a function class, and it leaves open whether the model learns a new task or recognizes one seen in training.
