---
type: assumption
summary: The CIFAR-10 experiments use networks with local receptive fields and two or three hidden layers of 3072 rectified linear units each.
axis: architecture
source: "[[hinton2022forward]]"
locator: "Section 4"
review: draft
---

The CIFAR-10 experiments use locally connected networks with local receptive fields. The networks have two or three hidden layers of $3072$ rectified linear units each, arranged as a $32\times32$ topographic map with three hidden units at each location, and each hidden unit has an $11\times11$ receptive field in the layer below.

```quote
Since FF is intended for networks where weight-sharing is not feasible, it was compared with a backpropagation net that used local receptive fields to limit the number of weights without seriously restricting the number of hidden units. The aim was simply to show that with plenty of hidden units, FF is comparable in performance to backpropagation for images that contain highly variable backgrounds.
The networks contained two or three hidden layers of 3072 ReLUs each. Each hidden layer is a 32 x 32 topographic map with 3 hidden units at each location. Each hidden unit has an 11 x 11 receptive field in the layer below
```

## Remarks

The source says that a fully connected network with two or three hidden layers overfits badly on CIFAR-10 and uses these local-receptive-field networks instead. For Forward-Forward, hidden units in the last hidden layer have 10 top-down inputs and in other layers they have up to 363 top-down inputs from an $11\times11$ receptive field in the layer above.
