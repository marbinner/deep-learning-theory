---
type: definition
kind: procedure
family: regularizer
summary: "A procedure that searches for a data augmentation policy of sub-policies of two image operations with probabilities and magnitudes, and trains the network with the policy it finds."
axis: objective
source: "[[cubuk2019autoaugment]]"
locator: "Section 3, Search space details"
built-from: ["[[Cutout]]"]
penalizes: "The training inputs: each image is transformed by a sub-policy of the learned policy drawn at random for it, whose two operations are applied with their learned probabilities and magnitudes."
stochastic: yes
review: draft
---

**AutoAugment** is a procedure that searches for a data augmentation policy for a target dataset and then trains the network with the policy it finds. A policy is a list of $N$ sub-policies; sub-policy $k$ is an ordered pair of image operations $\mathrm{op}_{k,1}, \mathrm{op}_{k,2}$, each with a probability $q_{k,j}$ of being applied and a magnitude $a_{k,j}$. For each image $x$ in a mini-batch, a sub-policy $k$ is drawn uniformly at random from $\{1,\dots,N\}$, and its two operations are applied in the order in which they are listed, each with its own probability:

$$\tilde{x} = \mathrm{op}_{k,2}\bigl(\mathrm{op}_{k,1}(x; a_{k,1}); a_{k,2}\bigr), \qquad k \sim \operatorname{Unif}\{1,\dots,N\},$$

where an operation that is not applied leaves the image as it was, so that $\tilde{x} = x$ when neither operation of the sub-policy is applied. The policy is chosen by a search algorithm, in the source a controller recurrent network trained by policy gradient, to maximize the validation accuracy of a child network trained with the policy; the search space of the source has 5 sub-policies of two operations each, drawn from 16 operations, and its final policy concatenates the sub-policies of the best 5 policies into 25 sub-policies.

```quote
Search space details: In our search space, a policy consists of 5 sub-policies with each sub-policy consisting of two image operations to be applied in sequence. Additionally, each operation is also associated with two hyperparameters: 1) the probability of applying the operation, and 2) the magnitude of the operation. [...] The first sub-policy specifies a sequential application of ShearX followed by Invert. The probability of applying ShearX is 0.9, and when applied, has a magnitude of 7 out of 10. We then apply Invert with probability of 0.8. The Invert operation does not use the magnitude information. We emphasize that these operations are applied in the specified order.
```

> [!notation]
> - $\tilde{x}$ — the augmented input: the image after the chosen sub-policy has been applied.
> - $N$ — the number of sub-policies in a policy.
> - $\mathrm{op}_{k,j}$ — the $j$-th image operation of sub-policy $k$.
> - $q_{k,j}$ — the probability with which operation $j$ of sub-policy $k$ is applied.
> - $a_{k,j}$ — the magnitude at which operation $j$ of sub-policy $k$ is applied, on the discrete scale of the operation.

## Remarks

- The source does not write the augmented input as a formula; the equation above is its words of Section 3, where a sub-policy is two operations "applied in sequence", each with a probability of being called and a fixed magnitude when it is. The source writes the sub-policy's two operations as "Operation 1" and "Operation 2", and the probability and the magnitude of each are its `probability` and `magnitude`.
- The 16 operations of the search space are ShearX, ShearY, TranslateX, TranslateY, Rotate, AutoContrast, Invert, Equalize, Solarize, Posterize, Contrast, Color, Brightness, Sharpness, [[Cutout]] and Sample Pairing (Table 6 in the appendix); each operation has a default range of magnitudes, which the source discretizes into 10 values, and the probability of applying an operation is discretized into 11 values. The operations without a magnitude, such as Invert and Equalize, ignore it. There is no explicit identity operation: an operation called with probability zero is the identity (Section 3).
- The search algorithm is a one-layer LSTM controller with 100 hidden units, trained by proximal policy optimization with learning rate 0.00035 to maximize the validation accuracy of the child network, which in the source's experiments is trained on a reduced subset of the dataset searched on — reduced CIFAR-10 for CIFAR-10 and CIFAR-100, reduced SVHN for SVHN, reduced ImageNet for ImageNet; the controller samples about 15,000 policies per dataset (Section 3). The source says that reinforcement learning was used out of convenience and that other discrete search algorithms may do as well (Section 5.1).
- The source applies the policy on top of the baseline pre-processing of each dataset. On CIFAR-10 the order is the baseline pre-processing, then the policy, then Cutout with the fixed region size of 16 pixels, so that Cutout can be applied twice to one image: once as an operation of the policy, with the magnitude the search chose, and once with the fixed size (Section 4.1). On full SVHN the baseline pre-processing includes Cutout with a region of 20 by 20 pixels, and the policy is applied in addition to it; on reduced SVHN Cutout is not used, because the source finds that it lowers the accuracy (Section 4.1).
- The source reports that the policies transfer between datasets and architectures, and that a policy learned on data closest to the target performs best: on SVHN the CIFAR-10 policy improves on the baseline but not as much as the SVHN policy (Section 5).
- The source reports that randomly sampled policies from the search space also improve on the baseline augmentation, but by less than the learned policy: on CIFAR-10 with Wide-ResNet-28-10 the learned policy reaches 2.6% test error, randomizing its probabilities and magnitudes 3.0%, and randomizing the whole policy 3.1% (Section 5.1).
