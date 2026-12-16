---
type: result
summary: On seven distribution shifts, cross-validation over blocks matches the best surgical block, while relative gradient norm (Auto-RGN) is the best one-run criterion and beats or ties full fine-tuning on every domain.
rigor: empirical
provenance: published
source: "[[lee2022surgical]]"
locator: "Section 4.2, Table 4"
assumes: ["[[Seven real-data domains for automatic layer selection]]", "[[Source-pretrained convolutional and CLIP backbones]]", "[[Early-stopped fine-tuning with a learning-rate sweep]]", "[[Surgical fine-tuning (definition)]]"]
unreported: [objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Layerwise costs of adaptation]]"]
review: draft
---

On the seven real-data domains of [[Seven real-data domains for automatic layer selection]], the source compares automatic ways of choosing which layers to tune against full fine-tuning and against surgical fine-tuning of each block (Section 4 and Table 4). The base networks are the source-pretrained ResNets of [[Source-pretrained convolutional and CLIP backbones]], with the schedule of [[Early-stopped fine-tuning with a learning-rate sweep]].

- **Cross-validation** runs [[Surgical fine-tuning (definition)|surgical fine-tuning]] separately for each block and selects the best block on a held-out target validation set. It performs best overall and corresponds in performance to the best surgical block for each dataset, at the cost of one fine-tuning run per block.
- **Relative gradient norm (Auto-RGN)** weights each tensor's learning rate by its normalized ratio of gradient norm to parameter norm in a single fine-tuning run. It matches or outperforms full fine-tuning on every domain and is the best of the methods that require only one fine-tuning run, with an average rank of $1.29$ against $2.71$ for full fine-tuning among the seven domains (Table 4), though it does not quite match cross-validation.

```quote
In Table 4, we compare Cross-Val with 6 methods (Full Fine-Tuning, Gradual Unfreeze (First $\rightarrow$ Last), Gradual Unfreeze (Last $\rightarrow$ First), $L_{1}$ Regularize, Auto-SNR, and Auto-RGN) that require only 1 fine-tuning run. We find that auto-tuning with relative grad norm (Auto-RGN) matches or outperforms fine-tuning all parameters on all domains and is the most competitive method that requires only 1 fine-tuning run although it does not quite match the performance of Cross-Val. We find that Cross-Val corresponds in performance to the best surgical fine-tuning result for each dataset, which is expected, as the validation and test sets are both held-out subsets of the same target distribution. Auto-SNR struggles to extract the most effective layers for tuning and hence does worse on most shifts than All and Auto-RGN.
```

## Method

The seven tasks are CIFAR-C, ImageNet-C, Living-17, Entity-30, CIFAR-Flip, Waterbirds and CelebA. On each, the compared methods are cross-validation over blocks, full fine-tuning, gradual unfreezing in both orders, an $L_1$ regularization baseline (Xuhong et al., 2018), Auto-SNR and Auto-RGN (Section 4.1). Auto-RGN computes for each tensor the ratio of the norm of its flattened gradient to the norm of its flattened parameters, normalizes the per-tensor values to $[0,1]$ at each epoch, and multiplies the base learning rate by the normalized value, so that a single run can favor layers with larger relative gradients. Auto-SNR uses the signal-to-noise ratio of each tensor's gradient across a minibatch and freezes layers below a tuned threshold. Cross-validation runs surgical fine-tuning for every block and chooses the block with the best held-out target accuracy. Table 4 reports target accuracies averaged with standard errors; the source reports no average rank for cross-validation and states that it requires as many fine-tuning runs as there are blocks.

## Remarks

- Auto-RGN is a heuristic weighting of all layers, not a hard selection of a fixed-size subset under an explicit parameter budget; it matches or outperforms full fine-tuning on every domain and strictly improves on five of the seven tasks without additional runs, though it does not match cross-validation.
- Cross-validation uses a held-out target validation set from the same target distribution as the test set; the source says its correspondence to the best surgical result is expected because the validation and test sets are both held-out subsets of the same target distribution.
- The comparison is empirical on these seven architectures, schedules and shifts; the source does not prove that Auto-RGN selects the optimal layers or that cross-validation's choice is optimal for every possible shift.
