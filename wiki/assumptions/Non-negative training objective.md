---
type: assumption
summary: The training objective takes only values greater than or equal to zero, as the statement that the modified loss and the original loss share their minima needs.
axis: objective
source: "[[barrett2021implicit]]"
locator: "Proposition A.10"
review: draft
---

The training objective is non-negative: it takes a value greater than or equal to zero at every parameter value, and the points where it takes the value zero are its global minima. Proposition A.10 of [[barrett2021implicit]] assumes only this, for the statement that the local minima of the objective and of the modified loss of [[Backward error analysis of gradient descent]] coincide.

```quote
Let $E$ be a non-negative loss. Then local minima of $E$ are local minima of the modified loss $\widetilde{E}$. Moreover, the two losses have the same interpolating solutions (i.e., locus of zeros).
```

## Remarks

- Non-negativity is what the proof of the zeros needs: a zero of a non-negative loss is a global minimum, so the gradient vanishes there and the penalty does too ([[barrett2021implicit]], Proposition A.10 and its proof).
- The statement about local minima uses less: the penalty is non-negative and vanishes at a critical point of the objective, so the local-minimum inequality of the objective keeps holding with the penalty added.
- The source states no smoothness, analyticity or boundedness condition for this proposition; those conditions delimit the regime where the modified equation approximates gradient descent ([[Moderate learning rate regime]]) and the differentiability condition of the theorem itself ([[Sufficiently differentiable loss]]).
