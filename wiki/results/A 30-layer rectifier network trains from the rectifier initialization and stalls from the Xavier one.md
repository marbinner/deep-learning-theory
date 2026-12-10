---
type: result
summary: On ImageNet, a 30-layer rectified convolutional network trains from the rectifier initialization while the Xavier initialization stalls with diminishing gradients.
rigor: empirical
provenance: published
source: "[[he2015delving]]"
locator: "Section 2.2, Figures 2 and 3"
assumes: ["[[ImageNet]]", "[[Rectified linear activation]]", "[[Stochastic gradient descent with momentum]]", "[[Cross-entropy loss]]", "[[Xavier initialization]]", "[[Rectifier initialization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On ImageNet, with rectified convolutional networks trained from scratch by stochastic gradient descent with momentum, the convergence of training depends on the initialization at large depth.

- At 30 layers (27 convolutional and 3 fully connected), the [[Rectifier initialization]] makes the model converge, while the [[Xavier initialization]] stalls: the error does not fall, and the source reports that the gradients are all diminishing.
- At 22 layers both initializations converge, and the rectifier initialization reduces the error earlier.
- The 30-layer model that the rectifier initialization makes trainable reaches 38.56/16.59 top-1/top-5 error, worse than the 14-layer model of the same paper at 33.82/13.34, so the depth it makes trainable does not improve accuracy.

The two initializations are the only thing varied: the data, the architecture, the optimizer and its hyperparameters are the same in the two runs of each comparison.

```quote
Next, we compare the two methods on extremely deep models with up to 30 layers (27 conv and 3 fc). We add up to sixteen conv layers with 256 $2\times$2 filters in the model in Table 1. Figure 3 shows the convergence of the 30-layer model. Our initialization is able to make the extremely deep model converge. On the contrary, the "Xavier" method completely stalls the learning, and the gradients are diminishing as monitored in the experiments.
```

## Method

The networks are convolutional, with rectified linear units and no parametric rectifier, and are trained on the 1000-class ImageNet 2012 training set from a random initialization, without pretraining, under the cross-entropy loss of the softmax over the 1000 classes, which the source calls the logistic loss. Training follows the paper's procedure: stochastic gradient descent with momentum $0.9$, weight decay $0.0005$, mini-batches of $128$, dropout of $50\%$ in the first two fully connected layers, the learning rate switched from $10^{-2}$ to $10^{-3}$ to $10^{-4}$ when the error plateaus, and about $80$ epochs. The 30-layer model is the paper's small model with sixteen additional convolutional layers of $256$ filters of size $2 \times 2$; the source reports the top-1 error of $3{,}000$ random validation images on the centre crop for the 22-layer curve (Figure 2) and does not state the protocol of the 30-layer curve (Figure 3); the accuracies are top-1/top-5 error on the validation set.

## Remarks

- The source does not report a measurement of the gradient magnitudes: it reports that the gradients of the Xavier run are diminishing as monitored in the experiment.
- The comparison is of training curves on one architecture family, one dataset and one optimizer, so it is evidence that the variance argument of [[Rectifier initialization keeps the activation variance constant across layers]] matters in practice at this depth, and not a general law about initializations.
- At 22 layers both initializations converge, and the source reports that the rectifier one starts reducing the error earlier (Figure 2). On the 14-layer model it has not observed a clear superiority of one over the other on accuracy: 33.90/13.44 against 33.82/13.34 top-1/top-5 error (Section 2.2).
