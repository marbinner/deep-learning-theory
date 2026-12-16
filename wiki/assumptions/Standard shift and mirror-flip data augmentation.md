---
type: assumption
summary: In the CIFAR-10 comparison, all models are trained with standard shift and mirror-flip data augmentation applied during training.
axis: data
source: "[[poggio2017why]]"
locator: "Section 4.1, Figure 6 caption"
review: draft
---

In the CIFAR-10 experiments of Figure 6 of [[poggio2017why]], all models are trained with standard shift and mirror-flip data augmentation applied during training. The caption gives only this name and says that the augmentation is applied during training; it does not state the shift range, padding or crop used.

```quote
The models are
all trained for 60 epochs with cross-entropy loss and standard shift
and mirror flip data augmentation (during training). The training
errors are higher than those of validation because of data
augmentation.
```

## Remarks

- The source calls the augmentation "standard shift and mirror flip" and applies it during training; it gives no pixel sizes or padding in the caption, so this note keeps the source's wording.
- The source reports that the training errors are higher than the validation errors because of this augmentation.
