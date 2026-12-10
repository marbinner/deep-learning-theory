---
type: definition
kind: object
summary: A network with one hidden layer that applies the ReLU activation to an affine map and a linear output layer, which in the source's experiment has one coordinate per class.
axis: architecture
source: "[[mulayoff2024exact]]"
locator: "Section 4 and Appendix K"
review: draft
---

A **fully connected ReLU network with a linear readout** has one hidden layer that applies the ReLU activation $\varphi$ to an affine map, and a linear output layer:

$$x^{(1)} = \varphi\bigl( W^{(1)} x + b^{(1)} \bigr), \qquad x^{(2)} = W^{(2)} x^{(1)} + b^{(2)} ,$$

with $W^{(1)}$ and $b^{(1)}$ the weights and biases of the hidden layer, and $W^{(2)}$ and $b^{(2)}$ those of the readout. The output dimension is the number of rows of $W^{(2)}$; the network of the source has one coordinate per class.

```quote
we used a single-hidden layer ReLU network with fully connected layers (with bias vectors). [...] each class was labeled with a one-hot vector, and the network was trained to predict the label without softmax.
```

## Remarks

- The source describes the architecture in its experiment section and gives its size in the appendix: one hidden layer, $1024$ units and $807{,}940$ parameters, on four classes. The numbers are those of one experiment and are not part of the definition, which fixes only the kind of network.
- The definition says nothing about the parameterization, the initialization or the width; a statement that holds for it says which of those it uses. It also says nothing about the loss, which is a condition on the objective.
- The last layer is linear in the sense that no activation follows it; the prediction is not passed through a softmax, as the source states in the quoted passage.