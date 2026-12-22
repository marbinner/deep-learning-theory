---
type: result
summary: The subnetwork left after pruning 81% of a network that has generalised, trained again from its initial weights without weight decay, reaches full test accuracy; at 90% test accuracy drops sharply.
rigor: empirical
provenance: published
source: "[[minegishi2023bridging]]"
locator: "Appendix H and Figure 17"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[No weight regularization]]", "[[Cross-entropy loss]]"]
uses: ["[[Iterative magnitude pruning]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [regime]
about: ["[[Grokking]]"]
supports: ["[[Delayed generalization is due to the late discovery of a good subnetwork]]"]
review: draft
---

A network is trained with weight decay until it generalises. A mask is taken from it in one round of [[Iterative magnitude pruning|magnitude pruning]], which removes the smallest weights. The remaining weights are set back to their initial values, and this subnetwork is trained again without weight decay. With 81% of the weights removed it reaches perfect test accuracy. With 90% removed, test accuracy decreases dramatically.

The authors define the critical pruning rate as the largest at which the subnetwork generalises without weight decay, and find it by raising the rate from 80% in steps of 1%.

```quote
we first explore the critical pruning ratio, which is the maximum pruning rate that can induce generalization without weight decay [...] if the pruning rate increases to 0.9, the test accuracy dramatically decreases. Thus, we gradually increased the pruning rate in increments of 0.01 from 0.8 and found that the $k=$ 0.81 is the critical pruning ratio. [...] We then compare the behavior of the grokked ticket without weight decay ($\alpha=0.0$) and the base model. Figure 17-b show the results of the experiments. As shown in the figure, the test accuracy reaches perfect generalization without weight decay. The results show that the grokked ticket with the critical pruning ratio does not require any weight decay during the optimization.
```

## Method

The appendix does not restate the task or the network. This note takes them to be the default of Section 3.1: addition modulo 67 with 40% of 2,211 equations in the training set, a multilayer perceptron with embedding dimension 500 and 48 hidden ReLU units, normally distributed initial weights, and [[AdamW]] at learning rate 0.001. The subnetwork is a `grokked ticket`, one whose mask is taken after the dense network has generalised. Its test accuracy without weight decay is plotted beside that of the dense network, which is the paper's base model. The number of seeds behind Figure 17 is not given.

## Remarks

- That generalization succeeds at the critical rate holds by the definition of that rate. The finding is that such a rate exists.
- The base model is trained with weight decay by default. The appendix shows no dense network of the same initial norm trained without weight decay, so the comparison does not isolate the structure of the mask.
- Pruning removes weights, so the subnetwork starts from a smaller norm than the dense network. An account by the weight norm is therefore not excluded by this experiment alone. [[Sparsity alone does not remove the grokking delay]] has the control for the norm, with weight decay on.
- Only test accuracy is reported, and no delay is given for the subnetwork.
- For [[Delayed generalization is due to the late discovery of a good subnetwork]] the result supports the claim that weight decay is no longer needed once the subnetwork is found. That weight decay is needed to find it is not tested here.
