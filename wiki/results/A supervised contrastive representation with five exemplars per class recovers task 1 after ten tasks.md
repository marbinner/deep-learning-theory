---
type: result
summary: "On a ten-task SplitCIFAR100 sequence, sequential supervised contrastive fine-tuning with a nearest-mean-of-exemplars classifier from five samples per class reaches 48.0% task-1 accuracy, against 20.8% for cross-entropy fine-tuning."
rigor: empirical
provenance: published
source: "[[davari2022probing]]"
locator: "Section 4.3, Table 6"
assumes: ["[[Ten-task SplitCIFAR100 sequence]]", "[[Supervised contrastive loss]]", "[[Sequential fine-tuning with supervised contrastive loss and nearest-mean-of-exemplars classification]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Feature erasure versus readout drift]]"]
review: draft
---

On the ten-task [[CIFAR-100|SplitCIFAR100]] sequence, sequential fine-tuning with the supervised contrastive loss followed by a nearest-mean-of-exemplars classifier built from $M = 5$ randomly chosen samples per class reaches $48.0\%$ accuracy on task 1 and $53.9\%$ average accuracy at the end of the sequence. Cross-entropy fine-tuning reaches $20.8\%$ task-1 accuracy and $35.5\%$ average accuracy; the same nearest-mean-of-exemplars procedure with $M = 5$ is close to Experience Replay with $M = 5$ ($52.1\%$ task-1 and $54.8\%$ average) and above LwF ($36.2\%$ and $47.7\%$), while not using the exemplars during training (Section 4.3, Table 6).

```quote
Table 6: Final Accuracy of 10-task SplitCIFAR100 sequence comparing only the observed accuracy and SupCon+NME. Supcon+NME gives superior performance to CL specific methods such as LwF and nearly matches the performance of ER with a similar memory size while not needing access to the memory during task training.
Method
Obs Acc. Task 1
Avg. Obs.
at T=10
Acc.
Finetuning(CE)
$20.8\%$
$35.5\%$
ER-M5
$52.1\%$
$54.8\%$
ER-M20
$61.3\%$
$65.2\%$
LwF
$36.2\%$
$47.7\%$
Finetune(SupCon) + NME-M5
$48.0\%$
$53.9\%$
```

> [!notation]
> - $M$ — the number of examples per class used to construct the nearest-mean-of-exemplars classifier.

## Method

Empirical. A ten-task SplitCIFAR100 sequence is trained sequentially with the supervised contrastive loss and no rehearsal. At the end of the sequence, a nearest-mean-of-exemplars classifier is built from $M = 5$ randomly chosen examples per class simulating re-encountering the old task; the class means are computed in the final representation and used for nearest-mean classification. The table compares this with cross-entropy fine-tuning, LwF and Experience Replay with $M = 5$ and $M = 20$ examples per class.

## Remarks

- This result is about a nearest-mean-of-exemplars classifier built on a fixed final representation, not about gradient retraining of an output layer; it shows that a representation trained with supervised contrastive loss supports recovery on old classes from few examples.
- The source still requires a small set of labelled examples per class at evaluation and does not use them as rehearsal data during training (Section 3.4).
- The source reports other datasets and architectures in Section 4 and Appendix 5.5; this note records the SplitCIFAR100 comparison in Table 6.
