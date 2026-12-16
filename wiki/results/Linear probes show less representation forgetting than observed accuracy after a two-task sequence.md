---
type: result
summary: "On a two-task SplitCIFAR10 sequence, accuracy of the trained head falls from 85% to 63.64% for ResNet after task 2, while the largest linear-probe drop is 5.72 points and early blocks are nearly unchanged."
rigor: empirical
provenance: published
source: "[[davari2022probing]]"
locator: "Section 4.4, Table 7"
assumes: ["[[CIFAR-10]]", "[[Two-task SplitCIFAR10 sequence]]", "[[Cross-entropy loss]]"]
uses: ["[[Linear probing (definition)]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, algorithm]
about: ["[[Feature erasure versus readout drift]]"]
review: draft
---

On a two-task SplitCIFAR10 sequence, with ResNet and VGG networks trained sequentially, the observed accuracy of the trained network on task 1 falls much more than the accuracy of an optimal linear probe trained on frozen activations of the network's blocks (Table 7). For ResNet, observed accuracy on task 1 after training task 2 is $63.64\%$ (from $85\%$ before), while the linear-probe accuracy of the last block falls from $85.82\%$ to $80.10\%$, a drop of $5.72$ points; the first two blocks slightly improve ($+1.08$ and $+1.26$ points) and the middle blocks change by at most $1.12$ points. For VGG, observed accuracy on task 1 after task 2 is $57.88\%$, while the largest linear-probe drop is $6.06$ points in block 3 and the earlier blocks change by at most $2.90$ points. The source reads this as representation forgetting concentrated in the top layers and much smaller than observed accuracy suggests (Section 4.4).

```quote
First we see that the observed accuracy decreases from $85\%$ to $63\%$, suggesting large degradation in performance and large forgetting. However, following the optimal classifier evaluation protocol the accuracy degradation is seen to be only $5.7\%$, without any CL method applied to control forgetting. This suggests that the representations are still highly useful for Task 1 despite training on Task 2. Second, similar to [38] we note that the forgetting is concentrated at the top layers. Indeed early layers in the network experience almost no representation forgetting and in some cases improve their usefulness with regards to Task 1.
```

## Method

Empirical. The networks are ResNet and VGG trained on the two-task SplitCIFAR10 setting of Ramasesh et al. (2020). For each block, an optimal linear classifier is trained on the block's frozen activations on task 1 before training task 2, and again on the network after training task 2, and both are evaluated on task 1's test data. The table reports the linear-probe accuracy before and after, its change, and the source's comparison with the CKA values reported by Ramasesh et al. The linear-probe classifiers are trained for 70 epochs with AdamW, learning rate $1 \times 10^{-3}$ and weight decay $5 \times 10^{-4}$, without data augmentation on SplitCIFAR10 (Section 4.4, Appendix 5.1).

## Remarks

- Linear-probe accuracy is a proxy for the usefulness of the representation and not the accuracy of the deployed class-incremental model; the trained head that gave $63.64\%$ is a different readout (Section 3.1, Limitations).
- The setting is task-incremental; the authors note that class-incremental continual learning is left for future work (Limitations and Future Work).
- The paper reports similar gaps between observed and linear-probe accuracy on longer sequences and multiple datasets in Section 4.1, but this note records the depth-wise result and its exact numbers from Table 7.
