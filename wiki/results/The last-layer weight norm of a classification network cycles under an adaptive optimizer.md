---
type: result
summary: In classification networks trained with Adam or AdamW and no explicit regularization, the last-layer weight norm alternates between rapid growth and plateaus, each transition marked by a training-loss spike.
rigor: empirical
provenance: published
source: "[[thilak2022slingshot]]"
locator: "Section 3.1, Figure 2; Appendix A.0.1-A.0.4"
assumes: ["[[No explicit regularization]]", "[[Adam]]", "[[AdamW]]", "[[Cross-entropy loss]]"]
about: ["[[Slingshot mechanism]]"]
unreported: [data, target, architecture, initialization, regime]
review: draft
---

A network that is being trained to classify reaches perfect training accuracy while its last-layer weight norm keeps growing, and then the norm alternates between phases of rapid growth and plateaus, with a sharp phase transition at each change. The source calls the full cycle from the growth phase to the plateau phase a **slingshot**, and reports that one training run typically shows several of them. At each transition from growth to plateau the training loss spikes, and the features of the earlier layers change rapidly, while they change relatively little during the growth phase.

The main experiment records six quantities: the training and validation losses, the training and validation accuracies, the norm of the classification layer's weights, and the relative change of the features of each earlier layer, which the source writes as $\lVert h^{(l)}_{t+1} - h^{(l)}_t \rVert / \lVert h^{(l)}_t \rVert$ for the features $h^{(l)}$ of layer $l$ at step $t$. On [[Modular arithmetic tasks]] — division modulo a prime, with a random fraction of the equations — a decoder-only transformer of two layers, width 128 and four attention heads, about 450,000 trainable parameters, trained with [[Adam]] at learning rate 0.001, weight decay zero, the denominator constant $\xi$ of [[Adam]] at $10^{-8}$, and minibatches of 512, reaches high training accuracy around step 300 and validation accuracy only after $10^5$ steps. During the terminal phase the norm cycles as described, and the training loss stays low while the norm grows and fluctuates while the norm is at a plateau.

The pattern is reported in the same paper for a vision transformer of 12 layers on 1000 samples of [[CIFAR-10]] with [[AdamW]] (five clear cycles), for a VGG11-like convolutional network without batch normalization and with it, for a six-layer fully connected network and for a six-layer deep linear network, each on 200 samples of [[CIFAR-10]] with [[AdamW]] at learning rate 0.001 and weight decay zero, and for a four-layer fully connected network on synthetic data with [[Adam]].

> [!notation]
> - $h^{(l)}_t$ — the features of layer $l$ at step $t$: the input of that layer's classifier read as a vector.

```quote
During the TPT, training exhibits a cyclic behaviour between stable and unstable regimes. [...] The norm grows rapidly sometime after the model has perfect classification accuracy on training data. A sharp phase transition then occurs when the model missclassifies training samples. This phase change is accompanied by a sudden spike in training loss, and a plateau in the norm growth of the final classification layer. [...] The features (pre-classification layer) show rapid evolution as the weight norm transitions from rapid growth to a growth plateau, and change relatively little at the norm growth phase. [...] We denote the observations above as the Slingshot Effect, which is defined to be the full cycle starting from the norm growth phase, and ending in the norm plateau phase. And empirically, a single training run typically exhibits multiple Slingshot Effects.
```

## Method

The metrics of the main experiment are the six the source lists, recorded on training and validation samples, on the two-layer decoder-only transformer of [[Grokking at the onset of slingshots]] trained on the division dataset: last-layer norm, train and validation loss, train and validation accuracy, and the relative change of the features of each transformer layer, plotted from step $10^4$ to show what happens during the norm growth and plateau phases. The source reports the step counts and hyperparameters of each experiment: 200 samples of [[CIFAR-10]] for the convolutional, fully connected and deep linear models, trained full-batch with learning rate 0.001, weight decay 0 and the denominator constant $\xi = 10^{-8}$; 1000 samples of [[CIFAR-10]] for the vision transformer of 12 layers with 10 million parameters, minibatch 128; and a four-layer fully connected network on a 128-dimensional synthetic dataset with three informative dimensions, 256 training and 256 validation samples and minibatch 128, trained with [[Adam]] at learning rate 0.001, weight decay zero and $\xi = 10^{-8}$.

## Remarks

- The source reports the cycles as an observation and offers no derivation of them from the update rule; its hypothesis about why they happen is stated separately, as a conjecture (see [[Slingshot mechanism]]). Nothing here is proved.
- The source names the part of the run at which the cycles appear the terminal phase of training: the phase after the model has perfect training accuracy and training continues. It does not define it by a number of steps, so the note names no condition on the regime.
- The source says the experiments of Appendix A are run with cross-entropy loss, that the transformers are optimized with cross-entropy loss, and its conclusion states the mechanism for cross-entropy loss with adaptive optimizers. It does not name the loss of the four-layer fully connected network on the synthetic dataset, and I found no experiment of the paper that names a different loss.
- The source says the cycles are observed only when classification models are trained with adaptive optimizers, and that they are absent with Adagrad and with stochastic gradient descent, with or without momentum; those absences are reported in [[Slingshot mechanism]].
- The source writes the constant in the denominator of the adaptive update as `ε`; this wiki writes it $\xi$, as [[Adam]] does. It writes the features of a layer as `h^l`; this wiki writes $h^{(l)}$.
- The note names the architectures the source tries in its text: transformers, convolutional networks and multilayer perceptrons. It also reports a six-layer deep linear network, for which the wiki has no architecture note.
- The note records no condition on the data or the target because the source reports the cycles for several datasets at once — algorithmic tables, subsets of [[CIFAR-10]] and a synthetic dataset — and an observation names the setups that were tried, each on its own, not a condition they share. The datasets of the main experiments are named in the statement and in the Method.