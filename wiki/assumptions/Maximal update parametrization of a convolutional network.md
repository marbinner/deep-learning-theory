---
type: assumption
summary: Each layer is divided by the square root of the dimension of the patch that it reads, the last layer carries a further factor of the inverse square root of the width, and the learning rate is width-independent.
axis: initialization
source: "[[cagnetta2023how]]"
locator: "Section II and Appendix A.2"
architectures: ["[[Convolutional networks]]"]
review: draft
---

The **maximal update parametrization of a convolutional network** is the parametrization in which the kernel of each layer is divided by the square root of the dimension of the patch that it reads, the kernel of the last layer carries a further factor of the inverse square root of the width, and the learning rate does not depend on the width.

The factor at the last layer makes the output at initialization vanish as the width grows, which is what keeps the network learning features in the limit of infinite width. The source uses the parametrization for its convolutional and its fully connected networks alike, and reports that increasing the width further does not affect its results (Appendix A.2).

```quote
To guarantee representation learning as $H$ grows, we consider the maximal update parametrization [52], equivalent to having the standard ${H}^{-1/2}$ scaling of the hidden layer weights plus an extra factor of ${H}^{-1/2}$ at the last layer.
```

## Remarks

- The source writes the width as `H`; this note says "the width". Its Appendix A.2 adds that the weights of the last layer are multiplied by an additional factor `H^{-1}`, which is the same factor as the standard ${H}^{-1/2}$ of the last layer times the extra ${H}^{-1/2}$.
- This is the maximal update parametrization of [[yang2021feature]], which the source cites as [52], applied to a convolutional network; that paper gives the parametrization for any architecture whose forward pass is a tensor program (Appendix C.1). The wiki states the fully connected case as [[Maximal update parametrization (definition)]]; this note states the convolutional case, in the way [[Convolutional NTK parameterization]] states the convolutional case of the neural tangent parametrization.
- The source does not give the distribution of the initial weights of these networks: the initializations it states are those of the one-step calculation of Section III.3 and of Appendix D. It names the maximal update parametrization of [[yang2021feature]] (its reference [52]), whose scaling is the one above.
- The source's fully connected networks use the same parametrization, and those results name the fully connected condition instead.
