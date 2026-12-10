---
type: assumption
summary: The in-context predictor is the most likely next token under the pretraining distribution conditioned on the prompt, which assumes that the model fits the pretraining distribution exactly.
axis: algorithm
source: "[[xie2022explanation]]"
locator: "Section 2, In-context predictor and task"
review: draft
---

The **in-context predictor** $f_n$ of a prompt $P$ is the most likely next token under the pretraining distribution conditioned on the prompt:

$$f_n(P) = \arg\max_{y} \mathbb{P}\left(y \mid P\right),$$

where the probability is under the pretraining distribution, and the prompt $P$ is the sequence of training examples and the query input. The predictor assumes that the model fits the pretraining distribution exactly, with enough data and expressivity, so that the question of in-context learning becomes the question of what the conditional distribution of completions given prompts is under the pretraining distribution. Nothing is assumed of how the model computes this conditional distribution, or of how it was trained.

> [!notation]
> - $P$ — a prompt: $k$ input-output pairs followed by a query input.

```quote
We analyze the in-context predictor $f_{n}(x_{\text{test}})=\argmax_{y}p(y|S_{n},x_{\text{test}})$, which outputs the most likely prediction over the pretraining distribution [...] We study the in-context predictor and its expected 0-1 error with $n$ examples $L_{\text{0-1}}(f_{n})=\mathbb{E}_{x_{\text{test}},y_{\text{test}}\sim p_{\text{prompt}}}[\mathbf{1}[f_{n}(x_{\text{test}})\neq y_{\text{test}}]]$.
```

## Remarks

- The source writes the predictor as `f_n` and the prompt as `S_n` followed by the test input; this wiki writes the prompt $P$ and the predictor $f_n$, following [[In-context learning (definition)]].
- The source writes the probability of the completion as $p(y \mid S_n, x_{\text{test}})$; this wiki writes it $\mathbb{P}(y \mid P)$, with $P$ the prompt that holds the examples and the query input.
- Fitting the pretraining distribution exactly is an assumption of the source, stated in its Section 1: the theory analyses the conditional distribution of a model that fits the distribution, not of a trained network. The simulations of [[In-context learning emerges from pretraining on a mixture of latent concepts]] train models that approximate the distribution.
- The predictor is the object of the analysis; it is not an estimator that is fit to data. The setup's algorithm part is fixed by this definition: the prediction is the argmax of the conditional distribution, with no training step on the prompt.
