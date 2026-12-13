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

The model $M$ **can in-context learn** $\mathcal{F}$ up to $\varepsilon$, with respect to a pair of distributions over the functions of the class and over the inputs — `D_F` and `D_X` in the source's notation — and a loss $\ell$, when

$$\mathbb{E}_{P}\left[\ell\left(M(P), f^\star(x_{\text{query}})\right)\right] \leq \varepsilon,$$

where the expectation is over the functions and the inputs of the prompt. The parameters $\theta$ of $M$ are fixed: they do not change when the model is given a prompt, and all of the adaptation happens in the forward pass.

```quote
Formally, let $D_{\mathcal{X}}$ be a distribution over inputs and $D_{\mathcal{F}}$ be a distribution over functions in $\mathcal{F}$. A prompt $P$ is a sequence $(x_{1},f(x_{1}),\ldots,x_{k},f(x_{k}),x_{\text{query}})$ where inputs (i.e., $x_{i}$ and $x_{\text{query}}$) are drawn i.i.d. from $D_{\mathcal{X}}$ and $f$ is drawn from $D_{\mathcal{F}}$. We say that a model $M$ can in-context learn the function class $\mathcal{F}$ up to $\epsilon$, with respect to $(D_{\mathcal{F}},D_{\mathcal{X}})$, if it can predict $f(x_{\text{query}})$ with an average error

$$\mathds{E}_{P}\left[\ell\left(M\left(P\right),f\left(x_{\text{query}}\right)\right)\right]\leq\epsilon,$$

(1)

where $\ell(\cdot,\cdot)$ is some appropriate loss function, such as the squared error.
```

> [!notation]
> - $P$ — a prompt: $k$ input-output pairs followed by a query input.
> - $M$ — the model, viewed as a map from a prompt to a prediction.
> - $x_{\text{query}}$ — the query input of a prompt: the input whose label is to be predicted.
> - $\varepsilon$ — the tolerance of a definition of in-context learning: the average loss at most $\varepsilon$.

## Remarks

- The definition is the one used by [[garg2022what]]. They call a model that satisfies it up to a small tolerance an in-context learner of $\mathcal{F}$, and note that the property belongs to the model alone, independently of how it was trained.
- [[brown2020language]] use the term for the inner loop of a meta-learning process: a language model is trained on a broad corpus and then adapts to a task from a prompt at inference time. Their usage does not require the prompt to come from a function class, and it leaves open whether the model learns a new task or recognizes one seen in training.
