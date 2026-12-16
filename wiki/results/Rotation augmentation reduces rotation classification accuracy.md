---
type: result
summary: "In MoCo trained on IN-100, adding random rotation augmentation reduces linear-probe accuracy on 4-class rotation prediction from 61.1% to 43.3% and IN-100 top-1 from 81.0% to 79.4%."
rigor: empirical
provenance: published
source: "[[xiao2021what]]"
locator: "Section 4 and Table 1"
unreported: [initialization]
architectures: ["[[Convolutional networks]]"]
about: ["[[Data augmentation theory]]"]
review: draft
---

A MoCo model with a ResNet-50 encoder trained on IN-100 for 500 epochs, with random rotation augmentation added to its standard cropping, flipping and blurring, is evaluated by linear probing on two tasks: 4-class classification of rotation angles and 100-class ImageNet object classification. Adding rotation lowers rotation-classification accuracy from 61.1% to 43.3% and IN-100 top-1 accuracy from 81.0% to 79.4% (Table 1). The source reads the drop as the augmentation's invariance discarding information required by the rotation-sensitive task.

```quote
Yet, the inductive bias introduced through such augmentations is a double-edged sword, as each augmentation encourages invariance to a transformation which can be beneficial in some cases and harmful in others: e.g., adding rotation may help with view-independent aerial image recognition, but significantly downgrade the capacity of a network to solve tasks such as detecting which way is up in a photograph for a display application.
```

## Method

The source trains MoCo and MoCo with random rotation augmentation on IN-100 (about 125k images) with a ResNet-50 backbone for 500 epochs, with learning rate decayed at epochs 300 and 400 and a queue of size 16,384, following the standard MoCo-v2 recipe (Section 4). Linear classifiers are trained on frozen features separately for the 4-class rotation task (images randomly rotated) and the 100-class object task (unrotated images); the paper reports accuracies for supervised, MoCo, MoCo with rotation and its LooC method in Table 1.

## Remarks

- The rotation task's label changes under the rotation augmentation, so the experiment is an instance of an augmentation that is not label-preserving for one of the two downstream tasks.
- The object-classification accuracy also falls slightly (81.0% to 79.4%), which the source describes as a downgrade; the rotation accuracy falls much more (61.1% to 43.3%).
- The source reports that its multi-head Leave-one-out Contrastive Learning (LooC) method, with a separate embedding space sensitive to rotation, reaches 65.2% on rotation classification and 80.2% top-1 on IN-100 with the rotation augmentation (Table 1).
- The result is empirical for this training setup and these two tasks; it does not prove that rotation information is impossible to recover from every contrastive representation trained with rotation augmentation.
