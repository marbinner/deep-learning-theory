---
type: result
summary: "On 5-way few-shot classification, MAML reaches 98.7% one-shot and 99.9% five-shot accuracy on held-out Omniglot characters and 48.70% and 63.11% on MiniImagenet, results the source calls comparable to or outperforming the state of the art."
rigor: empirical
provenance: published
source: "[[finn2017model]]"
locator: "Table 1 and Section 5.2"
about: ["[[Meta-learning theory]]"]
shows: []
assumes: ["[[miniImageNet]]", "[[Omniglot]]", "[[Cross-entropy loss]]", "[[Model-agnostic meta-learning (definition)]]"]
models: []
architectures: ["[[Convolutional networks]]"]
review: draft
---

On 5-way $K$-shot few-shot image classification (pick 5 unseen classes, give the model $K$ instances of each, and classify new instances within the 5 classes), trained with [[Model-agnostic meta-learning (definition)|MAML]] on tasks drawn from the Omniglot characters and evaluated on held-out characters, the model reaches 98.7% ± 0.4 one-shot and 99.9% ± 0.1 five-shot accuracy on Omniglot; trained on tasks drawn from 64 of the classes of [[miniImageNet|MiniImagenet]], with 12 classes for validation, and evaluated on its 24 remaining classes, it reaches 48.70% ± 1.84 one-shot and 63.11% ± 0.92 five-shot accuracy (Table 1 of [[finn2017model]]). The paper's own summary of the comparison is that MAML "achieves results that are comparable to or outperform state-of-the-art convolutional and recurrent models", and the caption notes that the Omniglot results "may not be strictly comparable since the train/test splits used in the prior work were not available". On MiniImagenet the first-order approximation of MAML, which drops the second derivatives, reaches 48.07% ± 1.75 and 63.15% ± 0.91, above the full method's 5-shot number; the paper reports the performance of the first-order method as "nearly the same as that obtained with full second derivatives".


## Method

The source trains on tasks drawn from 1200 Omniglot characters (irrespective of alphabet, with rotations by multiples of 90 degrees) and evaluates on the remaining characters; on MiniImagenet, the source reports 64 training classes, 12 validation classes and 24 test classes. The model is the four-module convolutional embedding of Vinyals et al. (2016), 64 filters per module (32 on MiniImagenet), with batch normalization, ReLU and 2×2 max-pooling (strided convolutions on Omniglot), and a softmax output; the loss is cross-entropy. The parameters are initialized at random, and the source gives no distribution for the initialization. The numbers in the statement are the entries of Table 1 marked "ours".

## Remarks

- The findings are table entries, not a single passage of the source: Table 1 has no prose statement of one number, and the paper's summary sentence (its caption) says only that MAML "achieves results that are comparable to or outperform state-of-the-art convolutional and recurrent models".
- The source notes that the Omniglot results "may not be strictly comparable since the train/test splits used in the prior work were not available" (Table 1 caption).
- The source reports no theory: the finding is empirical, on the two benchmarks it ran, with the protocol it followed; what the meta-objective does on tasks outside these two benchmarks is not measured here.