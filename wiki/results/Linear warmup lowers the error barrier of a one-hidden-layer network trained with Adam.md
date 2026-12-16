---
type: result
summary: "In a one-hidden-layer ReLU MLP on MNIST, linear warmup for 10 epochs lowers the test error barrier under Adam from 2.86 to 0.23 percentage points and under SGD from 0.05 to 0.02."
rigor: empirical
provenance: published
source: "[[altintas2023disentangling]]"
locator: "Section 4 and Table 2"
about: ["[[Onset of linear connectivity]]", "[[Linear mode connectivity]]"]
uses: ["[[Error barrier]]", "[[Linear mode connectivity (definition)]]"]
assumes: ["[[MNIST]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]", "[[Linear warmup]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Linear mode connectivity]]"]
quantity: ["[[Error barrier]]"]
unreported: [initialization, regime]
review: draft
---

For a one-hidden-layer ReLU MLP on [[MNIST]] trained for 200 epochs with the [[Cross-entropy loss|cross-entropy loss]], two runs from the same random initialization differing only in their sample of SGD noise have a test [[Error barrier|error barrier]] of 0.05 percentage points under [[Stochastic gradient descent with momentum|SGD with momentum]] at a high learning rate of 0.1, and of 0.02 with linear warmup for 10 epochs, 5% of training. Under [[Adam]] at a high learning rate of 0.005 the test barrier is 2.86 percentage points, and linear warmup lowers it to 0.23; the corresponding training barriers are 2.92 and 0.17, and 0.00 for both SGD settings. At a medium Adam learning rate of 0.001 the test barrier is 0.06. The source reads the reduction from warmup as suggesting that linear mode connectivity is determined early in training (Section 4 and Table 2).

```quote
Table 1already suggests that the optimization algorithm plays an important role in connectivity. We attempt to decouple its effect further over three dimensions: (1) Choice of the algorithm: SGD or ADAM (2), Learning Rate: High (0.005 for ADAM and 0.1 for SGD) denoted by $\uparrow$, and Medium (0.001 for ADAM and 0.01 for SGD), denoted by $\downarrow$ and (3) Warmup: either no warmup or linear warmup for 10 epochs, i.e. 5% of total training time. We display the resulting connectivity values when varying the minimal model along the outlined factors in Table 2. We again observe a very similar pattern; Switching to the ADAM optimizer results in a significantly less connected model. Using warm-up on the other hand leads to a significant reduction in barrier, suggesting that LMC is determined early in the training.

Table 2: Error barriers presented in percentage when changing the optimization setup for the minimal model, MLP with one hidden layer and ReLU activation.

SGD $\uparrow$ Lr
SGD $\uparrow$ Lr W-up
ADAM $\downarrow$ Lr
ADAM $\uparrow$ Lr
ADAM $\uparrow$ Lr + W-up

$\%\mathcal{B}_{\text{train}}$
0.00
0.00
0.00
2.92
0.17

$\%\mathcal{B}_{\text{test}}$
0.05
0.02
0.06
2.86
0.23
```

## Method

Two runs start from the same random initialization and differ only in their sample of SGD noise (data ordering and augmentations). The model is a one-hidden-layer ReLU MLP trained for 200 epochs with the cross-entropy loss; the error barrier is the maximum error along the linear interpolation at 11 equally spaced mixing weights minus the mean endpoint error, expressed in percentage points. The source compares SGD at the high learning rate and Adam at the medium and high learning rates, with linear warmup for 10 epochs (5% of total training time) tested for SGD at the high learning rate and for Adam at the high learning rate. It does not state the initialization distribution, so `initialization` is listed as unreported; it studies no asymptotic regime, so `regime` is listed as unreported.

## Remarks

- The result is empirical and holds for the one-hidden-layer model on MNIST. It shows that an intervention applied at the start of training changes the final barrier, not that a quantity measured during early training predicts the barrier.
- The source reports that varying the batch size, turning off momentum, adding weight decay or using a cosine learning-rate schedule does not significantly change the behaviour in its preliminary experiments, and that gradient clipping preserves linear mode connectivity (Appendix C of the source).
