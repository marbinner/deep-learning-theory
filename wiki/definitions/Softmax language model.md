---
type: definition
kind: object
axis: architecture
summary: A sequence model that maps a context to a vector and each token to a vector, and gives the next token a probability proportional to the exponential of their inner product.
source: "[[park2023linear]]"
locator: "Background on Language Models"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A **softmax language model** maps a context $x$ to an embedding vector $e(x)$ in a representation space $\mathbb{R}^D$, and each token $v$ of a vocabulary to an unembedding vector $g(v)$ in a separate representation space $\mathbb{R}^D$. It gives the next token the distribution

$$\mathbb{P}(v \mid x) \propto \exp\bigl(e(x)^\top g(v)\bigr).$$

The two spaces have the same dimension $D$ but are distinct: one holds the representation of a context, the other the representation of a token. This is the form in which the paper writes the output of a language model, and the theorems below are about any model of this form.

```quote
Formally, a language model takes in context text $x$ and samples output text. [...] To define a probability distribution over outputs, the language model first maps each context $x$ to a vector $\lambda(x)$ in a representation space $\Lambda\simeq\mathbb{R}^{d}$. We will call these embedding vectors. The model also represents each word $y$ as an unembedding vector $\gamma(y)$ in a separate representation space $\Gamma\simeq\mathbb{R}^{d}$. The probability distribution over the next words is then given by the softmax distribution: $$\mathbb{P}(y~|~x)\propto\exp(\lambda(x)^{\top}\gamma(y)).$$
```

> [!notation]
> - $e(x)$ — the embedding vector of the context $x$.
> - $g(v)$ — the unembedding vector of the token $v$.
> - $v$ — a token of the vocabulary.
> - $D$ — the dimension of the representation spaces.

## Remarks

The source writes `\lambda(x)` for the embedding vector and `\gamma(y)` for the unembedding vector, and `d` for the dimension of both spaces. This note writes $e(x)$, $g(v)$ and $D$ because $\lambda$ is a penalty strength and $d$ an input dimension in this wiki's notation.

The source notes that the unembedding space is only an affine space, because the softmax is invariant to adding a constant to the unembedding vectors: the transformation of Equation 3.1 of the source adds a constant to every unembedding vector and applies an invertible linear map and its inverse-transpose to the two spaces together, which leaves every inner product $e(x)^\top g(v)$ unchanged and so leaves the softmax unchanged. The differences $g(v) - g(v')$ of two unembedding vectors, which the definition below uses, are unaffected by such a shift.
