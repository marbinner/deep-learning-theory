---
type: assumption
summary: Each layer's kernel is divided by the square root of the width, the last layer's carries a further factor of the inverse square root of the width, and the learning rate does not depend on the width.
axis: initialization
source: "[[cagnetta2023how]]"
locator: "Section II and Appendix A.2"
architectures: ["[[Convolutional networks]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **maximal update parametrization of a convolutional network** is the parametrization in which the weights of every hidden layer are scaled by the inverse square root of the width, the weights of the last layer carry a further factor of the inverse square root of the width, and the learning rate does not depend on the width.

The factor at the last layer makes the output at initialization vanish as the width grows, which is what keeps the network learning features in the limit of infinite width. The source uses the parametrization for its convolutional and its fully connected networks alike, and reports that increasing the width further does not affect its results (Appendix A.2).

```quote
To guarantee representation learning as $H$ grows, we consider the maximal update parametrization [52], equivalent to having the standard ${H}^{-1/2}$ scaling of the hidden layer weights plus an extra factor of ${H}^{-1/2}$ at the last layer.
```

## Remarks

- The source writes the width as `H`; this note says "the width". Its Appendix A.2 adds that the weights of the last layer are multiplied by an additional factor `H^{-1}`, which is the same factor as the standard ${H}^{-1/2}$ of the last layer times the extra ${H}^{-1/2}$. The source also states, for every layer but the last, the standard scaling $d_{\text{in}}^{-1/2} W$ of the fully connected linear form of Eq. (14), "which guarantees that the outputs remain of order $1$ when $d_{\text{in}}$ is varied"; the statement above follows the description of the maximal update parametrization itself, which scales the weights with the width `H`.
- This is the maximal update parametrization of [[yang2021feature]], whose Section C.1 defines it for any architecture whose forward pass is a tensor program; the source cites that paper as [52] in Section II and cites a different paper of the same author as [66] in Appendix A.2. The wiki states the fully connected case as [[Maximal update parametrization (definition)]]; this note states the convolutional case, in the way [[Convolutional NTK parameterization]] states the convolutional case of the neural tangent parametrization.
- The source does not give the distribution of the initial weights of these networks: the initializations it states are those of the one-step calculation of Section III.3 and of Appendix D. The source describes the parametrization it uses as the standard $H^{-1/2}$ scaling of the hidden layer weights plus an extra $H^{-1/2}$ at the last layer (Section II), and, in Appendix A.2, as an additional factor $H^{-1}$ on the weights of the last layer.
- The source's fully connected networks use the same parametrization, and those results name the fully connected condition instead.
