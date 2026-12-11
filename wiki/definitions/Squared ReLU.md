---
type: definition
kind: object
family: activation
aliases: [squared ReLU, ReLU squared, ReLU^2]
summary: "The square of the rectifier, applied to each entry of its input; the activation of the feed-forward block of Primer."
axis: architecture
source: "[[so2021primer]]"
locator: "Section 3"
formula: "\\max(0, x)^2"
review: draft
---

The **squared ReLU** is the activation

$$\varphi(x) = \max(0, x)^2,$$

the square of the rectifier [[ReLU]], applied to each entry of its input: an entry at or below zero becomes zero, and a positive entry $x$ becomes $x^2$. The source introduces it as one of the two modifications that give its searched Transformer, Primer, most of its gain, in place of the rectifier of the feed-forward block.

```quote
The most effective modification is the improvement from a ReLU activation to a squared ReLU activation in the Transformer’s feed forward block. [...] Rectified polynomials of varying degrees have been studied in the context of neural network activation functions [...] but are not commonly used; to the best of our knowledge, this is the first time such rectified polynomial activations are demonstrated to be useful in Transformers.
```

## Remarks

- The source places the activation in the feed-forward block of the Transformer, where the rectifier sits in the [[Position-wise feed-forward network|position-wise feed-forward network]]; in the program listing of its Appendix it is the `MAX` primitive followed by the `SQUARE` primitive (Appendix A.5, Figure 26).
- The source reports that squared ReLU has asymptotics as $x \to \infty$ different from those of the rectifier, [[GELU]] and Swish (Figure 6 left), and that it is equivalent to a [[ReGLU|GLU]] variant when that variant's two weight matrices are equal and squared ReLU is immediately preceded by a linear transformation with the same weight matrix; it reads this as squared ReLU capturing the benefits of the GLU variants without additional parameters (Section 3).
- The source reports that squaring the feed-forward ReLU is one of the two modifications that produce the most robust improvements across the two codebases it ablates, and that the Primer-EZ modifications reduce the training compute of Switch Transformer by a factor of 1.5, while adding squared ReLUs to Synthesizer reduces its training compute by a factor of 2.0 (Sections 3 and 4).
- The properties of the family that the source does not state are left empty: it says nothing in words about smoothness, monotonicity, boundedness, positive homogeneity, whether the activation is a polynomial of its input, or gating.
