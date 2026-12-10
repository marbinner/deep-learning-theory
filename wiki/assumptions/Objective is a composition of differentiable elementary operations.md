---
type: assumption
summary: The training objective is computed by a composition of a finite set of elementary operations whose derivatives are known, so that the chain rule gives the derivative of the whole.
axis: objective
source: "[[baydin2018automatic]]"
locator: "Section 3"
review: draft
---

The training objective is computed by a composition of a finite set of elementary operations, each of which has a known derivative, so that the derivative of the objective with respect to the parameters follows from the derivatives of those operations through the chain rule. The network, the loss and the composition of the layers are themselves built from such operations: the binary arithmetic operations, the unary sign switch, and transcendental functions such as the exponential, the logarithm and the trigonometric functions, of which a matrix product and a pointwise activation are themselves compositions.

```quote
AD can be thought of as performing a non-standard interpretation of a computer program where this interpretation involves augmenting the standard computation with the calculation of various derivatives. All numerical computations are ultimately compositions of a finite set of elementary operations for which derivatives are known (Verma, 2000; Griewank and Walther, 2008), and combining the derivatives of the constituent operations through the chain rule gives the derivative of the overall composition. Usually these elementary operations include the binary arithmetic operations, the unary sign switch, and transcendental functions such as the exponential, the logarithm, and the trigonometric functions.
```

## Remarks

- The condition is on the objective as a composition, and not on the size of the network or on the data: it says that the computation is differentiable operation by operation, which is what makes the backward pass of [[Backpropagation (definition)|backpropagation]] well defined.
- It does not require the objective to be differentiable everywhere. An operation without a derivative at a point, such as the rectifier at zero, leaves the derivative of the composition undefined there, and an implementation chooses a value; the condition is what the statements of [[Backpropagation]] that rest on it need, and they say so where it matters.
- A loss computed by a procedure that is not a composition of differentiable operations is not covered: the derivative does not follow from the chain rule, and the statements that assume this condition do not apply to it.
