---
type: definition
kind: property
summary: A run of adversarial training shows robust overfitting when the robust test error rises after an earlier best checkpoint while the robust training loss keeps falling.
source: "[[rice2020overfitting]]"
locator: "Section 1"
review: draft
---

A run of [[adversarial training]] **shows robust overfitting** when, after some point of training, the robust loss on the training set keeps falling while the robust error on the test set rises, so that the checkpoint of lowest robust test error lies before the end of training. The robust error is the error of the trained classifier on inputs that the adversary attacks, and the robust training error is the same quantity on the training inputs. In the CIFAR-10 and CIFAR-100 runs the rise begins shortly after the first discrete decay of the learning rate; on SVHN it begins before the decay, which the source attributes to the lower initial learning rate.

```quote
A key finding of our paper is that, unlike in traditional deep learning, overfitting is a dominant phenomenon in adversarially robust training of deep networks. That is, adversarially robust training has the property that, after a certain point, further training will continue to substantially decrease the robust training loss of the classifier, while increasing the robust test loss. This is shown, for instance, in Figure 1 for adversarial training on CIFAR-10, where the robust test error dips immediately after the first learning rate decay, and only increases beyond this point. We show that this phenomenon, which we refer to as “robust overfitting”, can be observed on multiple datasets beyond CIFAR-10, such as SVHN, CIFAR-100, and ImageNet.
```

## Remarks

- The property is about the shape of a learning curve over training, not about the model at one time: a run shows it only in comparison with an earlier checkpoint of the same run.
- The source distinguishes robust overfitting from catastrophic overfitting, in which training against a weak adversary produces a model that a stronger adversary defeats; robust overfitting is measured under the same adversary that was used in training ([[rice2020overfitting]], Section A.4).
- The source's Figure 1 illustrates the definition on CIFAR-10: the model reaches 43.2% robust test error shortly after the first decay and 51.4% at the end of training, against a 10-step projected gradient descent adversary with $\ell_\infty$ radius $8/255$.