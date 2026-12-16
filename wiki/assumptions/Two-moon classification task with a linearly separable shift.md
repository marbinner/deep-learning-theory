---
type: assumption
summary: "The two classes of a two-dimensional binary classification — the source's two-moon task — with the points of one set shifted slightly so that the classes become linearly separable with a small margin."
axis: data
source: "[[pezeshki2021gradient]]"
locator: "Section 2 and Appendix B.2, Figure 1"
review: draft
---

The task is a two-dimensional binary classification of two classes, the task the source calls two-moon classification, in which the two classes form two interleaved half-moons. In one arrangement the data is not linearly separable; in the other the points of one set are shifted slightly so that the two classes are linearly separable along the horizontal axis with a small margin $\Delta = 0.1$. The condition is the shifted arrangement: the classes are separable by a feature that explains the labels of the training set with a small margin, while the other axis is also relevant for the data distribution.

```quote
A two-layer ReLU network with 500 hidden units is trained with cross-entropy loss for two different arrangements of the training points. The difference between the two arrangements is that, in one setting, the data is not linearly separable, but a slight shift makes it linearly separable in the other setting. This small shift allows the network to achieve a negligible loss by only learning to discriminate along the horizontal axis, ignoring the other.
```

> [!notation]
> - $\Delta$ — the margin with which the shifted arrangement is linearly separable along the horizontal axis; the source takes $\Delta = 0.1$.

## Remarks

- The source introduces the arrangement in Section 2 and uses it in the experiments of Appendix B; Figure 1 compares the arrangements with and without [[pezeshki2021gradient]]'s Spectral Decoupling.
- Both axes are relevant for the data distribution, and the training data allows the learning to explain the labels with only one feature, overlooking the other (Appendix B.2).