---
type: assumption
summary: The target is the output of a fixed sequence-to-sequence regression map, whose value at a position is an inner product with a fixed direction, over inputs that are Gaussian on a window of positions and zero after it.
axis: target
source: "[[sabbaghi2024]]"
locator: "Section 5, Equation (5.1)"
review: draft
---

The target is a regression map on sequences, not a classification label: the model reads a value at every position, and the value it is asked for at one position is the inner product of a fixed direction with the input at that position and its neighbours, so that shifting the input shifts the output the same way. The training inputs carry values on the first positions of a window and are zero after it, and the test inputs carry values at every position.

```quote
Here, $\alpha$ and $\beta$ are some constants, and we assume $\|\theta\|=1$. The translational symmetries should now be clear from Equation 5.1; if we apply a (circular) shift to the input, then the output will undergo the same type of shift. [...] We consider a length-generalization scenario where, for a given integer $n_{1}\leq n$, the training set will include sequences [...] where the values at the first $n_{1}$ positions are generated according to the Gaussian distribution [...] and the rest are zero-padded. [...] To measure the performance, we consider the MSE loss.
```

## Remarks

- The condition fixes the target and says nothing about the data distribution beyond the window and the padding: the values on the window are drawn independently from a standard Gaussian at every position, and the model is scored by the mean squared error at every position, the padded ones included.
- The task captures the alignment structure of digit-wise addition rather than addition itself: the source presents it as a simplified regression task whose translational symmetry is the one that addition has, and the experiments behind the paper are on arithmetic with a digit format (its Sections 3.1 and 5).
- It is not the [[Decimal addition task]] or the [[Modular addition task]]: those are classification tasks over digit or residue tokens, and this one is a regression task over continuous inputs.