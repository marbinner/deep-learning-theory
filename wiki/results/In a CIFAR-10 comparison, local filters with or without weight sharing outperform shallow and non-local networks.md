---
type: result
summary: In a CIFAR-10 experiment, two five-layer locally connected networks, one with shared filters and one with a separate filter at each location, significantly outperform shallow and five-layer fully connected networks.
rigor: empirical
provenance: published
source: "[[poggio2017why]]"
locator: "Section 4.1, Figure 6 and its caption"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Standard shift and mirror-flip data augmentation]]"]
unreported: [initialization, algorithm]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
about: ["[[Inductive bias of convolution]]"]
review: draft
---

In the CIFAR-10 comparison reported in Figure 6 of [[poggio2017why]], two five-layer convolutional networks are trained: one shares its filter weights across spatial locations, and the other has different filter parameters at each spatial location. Each has four convolutional layers of $3 \times 3$ filters with stride two and 16, 32, 64 and 128 feature maps, followed by a fully connected classifier layer; two-layer and five-layer fully connected networks with 512 units in each hidden layer are trained for comparison. The source reports that the models with hierarchical locality significantly outperform the shallow and hierarchical non-local networks, and states that the main advantage of deep convolutional networks comes from hierarchical locality instead of weight sharing. The source gives no sample size at which a model succeeds and no test-error values in the caption or the surrounding text; the comparison is at a fixed training set, so it measures accuracy rather than sample complexity.

```quote
Figure 6: We show that the main advantage of deep Convolutional
Networks (ConvNets) comes from "hierarchical locality" instead of
weight sharing. We train two 5-layer ConvNets with and without
weight sharing on CIFAR-10. ConvNet without weight sharing has
different filter parameters at each spatial location. There are 4
convolutional layers (filter size 3x3, stride 2) in each network.
The number of feature maps (i.e., channels) are 16, 32, 64 and 128
respectively. There is an additional fully-connected layer as a
classifier. The performances of a 2-layer and 5-layer
fully-connected networks are also shown for comparison. Each hidden
layer of the fully-connected network has 512 units. The models are
all trained for 60 epochs with cross-entropy loss and standard shift
and mirror flip data augmentation (during training). The training
errors are higher than those of validation because of data
augmentation. The learning rates are 0.1 for epoch 1 to 40, 0.01 for
epoch 41 to 50 and 0.001 for rest epochs. The number of parameters
for each model are indicated in the legends. Models with
hierarchical locality significantly outperform shallow and
hierarchical non-local networks.
```

## Method

The runs are on [[CIFAR-10]] image classification. The convolutional networks have four convolutional layers of filter size $3 \times 3$ with stride two and 16, 32, 64 and 128 feature maps, followed by a fully connected classifier; the locally connected variant has a different filter parameter at each spatial location, while the convolutional variant shares one filter across locations. The fully connected baselines have two or five layers with 512 units per hidden layer. All models are trained for 60 epochs with the [[Cross-entropy loss|cross-entropy loss]] and standard shift and mirror-flip data augmentation during training; the learning rate is 0.1 for epochs 1 to 40, 0.01 for epochs 41 to 50, and 0.001 for the remaining epochs. The source indicates parameter counts in the figure legends.

## Remarks

- The comparison keeps local receptive fields in both convolutional networks and changes only whether the filters are shared across spatial locations; the fully connected networks of the comparison differ from the convolutional ones in both respects. The source's statement that hierarchical locality rather than weight sharing is the source of the advantage is the caption's conclusion from this comparison and from the approximation results of Section 3 of [[poggio2017why]].
- The source reports no test-error values or sample sizes in the caption or in the text around Figure 6; the evidence is the qualitative statement of the caption that models with hierarchical locality significantly outperform the shallow and hierarchical non-local networks. This is not a sample-complexity measurement, and it does not say how many examples each architecture needs to learn the task.
- The optimizer and the initialization are not reported in the caption; the caption gives only the number of epochs and the learning-rate schedule. The caption does report that all models were trained for 60 epochs on CIFAR-10 with the cross-entropy loss and data augmentation.
