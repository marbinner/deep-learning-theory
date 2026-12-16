---
type: result
summary: On MNIST, with the digit 3 omitted entirely from a temperature-20 transfer set, a distilled small network makes 206 test errors, 133 of them on 3s; raising the 3-class bias by 3.5 leaves 14 errors on 3s.
rigor: empirical
provenance: published
source: "[[hinton2014distilling]]"
locator: "Section 3"
assumes: ["[[MNIST]]", "[[Knowledge distillation (definition)]]", "[[Cross-entropy loss]]", "[[Rectified linear activation]]", "[[Transfer set with no example of an omitted class]]", "[[Dropout (definition)]]", "[[Weight decay (definition)]]"]
unreported: [initialization]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Knowledge distillation]]"]
review: draft
---

On [[MNIST]], a transfer set from which every example of the digit $3$ has been omitted, so that under the [[Transfer set with no example of an omitted class|transfer-set condition]] the $3$ is a class the distilled model has never seen, still lets the model classify $3$s. The distilled model makes 206 test errors, of which 133 are on the 1010 threes of the test set; most errors come from the learned bias of the $3$ class being too low, and increasing that bias by 3.5 leaves 109 errors of which 14 are on threes, so that with the right bias the model gets 98.6% of the test $3$s correct. When the transfer set contains only the $7$s and $8$s of the training set, the model makes 47.3% test errors, and reducing the biases of the $7$ and $8$ classes by 7.6 takes this to 13.2%.

```quote
We then tried omitting all examples of the digit 3 from the transfer set. So from the perspective of the distilled model, 3 is a mythical digit that it has never seen. Despite this, the distilled model only makes 206 test errors of which 133 are on the 1010 threes in the test set. Most of the errors are caused by the fact that the learned bias for the 3 class is much too low. If this bias is increased by 3.5 (which optimizes overall performance on the test set), the distilled model makes 109 errors of which 14 are on 3s. So with the right bias, the distilled model gets 98.6% of the test 3s correct despite never having seen a 3 during training. If the transfer set contains only the 7s and 8s from the training set, the distilled model makes 47.3% test errors, but when the biases for 7 and 8 are reduced by 7.6 to optimize test performance, this falls to 13.2% test errors.
```

## Method

Empirical. The teacher is a single large network with two hidden layers of 1200 rectified linear units trained on all 60,000 training cases "strongly regularized using dropout and weight-constraints" and inputs "jittered by up to two pixels in any direction"; the student is a smaller network with two hidden layers of 800 rectified linear units, "regularized solely by adding the additional task of matching the soft targets produced by the large net at a temperature of 20". The omitted-class experiment removes every example of the digit 3 from the transfer set and trains the student on what remains. The reported test-error counts are from the test set of MNIST, which still contains examples of the omitted class. The bias correction is chosen to optimize overall test performance, so the numbers after it are an oracle adjustment of the paper, not of the trained model. The paper gives no initialization for these networks; it says only that, in the speech experiments, "the models are randomly initialized with different initial parameter values".

## Remarks

- The student never sees a 3 during training and still places test 3s in a region where they are recognized, once its output bias for the class is corrected; without the correction most of its errors on 3s come from the bias of the class being too low, not from its ranking of a 3 among the other classes.
- The paper presents the experiment as evidence that the relative probabilities of incorrect answers carry information about how the teacher generalizes; it reports no model in which the correction is learned rather than chosen on the test set.
- The paper also reports a transfer set of only the 7s and 8s, where the student makes 47.3% test errors before the bias correction and 13.2% after it; this page records the omitted-digit experiment, and the 7s-and-8s case is the same condition taken further.