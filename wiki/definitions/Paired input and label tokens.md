---
type: definition
kind: object
summary: The tokens of a prompt in which each input and the label the model gives it are placed in the same token, and the query in a token of its own.
axis: data
source: "[[vonoswald2023transformers]]"
locator: "Section 3"
models: ["[[Linear regression]]"]
review: draft
---

Let the prompt of an in-context learning experiment carry $n$ examples $(x_i, y_i)$, with inputs $x_i \in \mathbb{R}^{d}$ and labels $y_i \in \mathbb{R}$, and one query input $x_{\text{query}}$. **Paired input and label tokens** are the tokens in which the input of an example and the label that belongs to it sit in one token vector,

$$e_i = (x_i, y_i), \qquad i = 1, \dots, n ,$$

and in which the query token carries the query input and a zero in the coordinates of the label,

$$e_{n+1} = (x_{\text{query}}, 0) .$$

The two parts have $d$ and $1$ coordinates, so every token is a vector of $\mathbb{R}^{d+1}$, and the first $d$ coordinates of $e_i$ are the input while its last coordinate is the label.

> [!notation]
> - $e_i$ — token $i$ of the sequence that the layers act on: an input and its label in one vector.

```quote
In this section, we follow the assumption of Proposition 1 tightly and construct our tokens by concatenating input and target data, $e_{j}=(x_{j},y_{j})$ for $1\leq j\leq N$, and our query token by concatenating the test input and a zero vector, $e_{N+1}=(x_{\text{test}},0)$ . We show how to lift this assumption in the last section of the paper.
```

## Remarks

- This is a condition on the data of the experiment, not on the model: it says what the sequence that the layers read looks like. [[A linear self-attention layer implements one step of gradient descent]] is stated for tokens of this form, and so is [[Stacked linear self-attention layers perform further gradient steps]].
- It is not the token layout of a language model. [[vonoswald2023transformers]] ask in their Section 4 whether a model can build this layout itself, and construct an attention layer that copies the label of one token into its neighbour (their Proposition 3); see [[A copying attention layer can build the token format for gradient descent]].
- The source writes the tokens as `e_j = (x_j, y_j)` with `N` examples and the query as `e_{N+1} = (x_{\text{test}}, 0)`. In the statement of Proposition 1 the label coordinate of the test token is instead set to minus the prediction of the initial weight matrix on the query input, and negated after the layer, which gives the same prediction.
- [[akyurek2023what]] use a related but different layout: they encode an input and a label as the two vectors $\tilde{x}_i = [0, x_i]$ and $\tilde{y}_i = [y_i, \mathbf{0}_d]$, each of $d+1$ coordinates, and put the two in different rows of the input matrix that the layers read (their Section 2.3, and the input matrix of Theorem 1).
