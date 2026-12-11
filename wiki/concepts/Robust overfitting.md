---
type: concept
summary: In adversarial training the robust test error rises late in training while the robust training loss keeps falling.
home: "[[Generalization]]"
prerequisites: ["[[Adversarial examples]]", "[[Adversarial training]]"]
frameworks: []
models: []
architectures: ["[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In adversarial training, the checkpoint of lowest robust test error usually comes before the end of training: further training keeps lowering the robust training loss while the robust test error rises.

**Robust overfitting** is the name that [[rice2020overfitting]] gave to this behaviour of adversarially trained networks. It matters because it reverses the practice that standard deep learning settled on, of training for as long as possible and keeping the final model: in adversarial training the final model is typically less robust than one from the middle of training. It also changes how results on adversarial robustness are read, since the gain of a new training algorithm can be matched by stopping the simplest one early. The phenomenon is measured rather than derived: the source reports it on four image datasets, against two perturbation models, and attributes it to the adversarial training formulation, while saying that it is not fully explained.

## Intuition

In standard training the test loss generally keeps falling as the training loss falls, which is why training to convergence is common practice ([[rice2020overfitting]], Section 3.1). Robust overfitting is the opposite pattern in the robust loss. After a point in training, the robust loss on the training set continues to fall while the robust test error rises, so the model's worst-case loss on the examples it was trained on keeps falling while its worst-case loss on examples it has not seen rises.

The rise is tied to the learning-rate schedule. In the CIFAR-10 curves it begins shortly after the first discrete decay of the learning rate, where the robust test error dips and then turns upward; on SVHN it begins before the decay; the source shows the same turn under other schedules. It is not the same as [[tempered and catastrophic overfitting|catastrophic overfitting]], in which a model trained against a weak adversary has no robustness against a stronger one: robust overfitting is a loss of robust test performance under the same adversary that was used in training, and the source notes that it cannot be detected on the training set ([[rice2020overfitting]], Section A.4).

The source does not give a mechanism for the rise. It reports that the effect is not removed by changing the hypothesis class size, by explicit regularization or by data augmentation, and concludes that the effect is not fully explained by either classical statistics or modern deep learning ([[rice2020overfitting]], Sections 3.3, 4 and 5).

## The smallest model that shows it

The smallest network in which the source exhibits the effect is a pre-activation ResNet18 on [[CIFAR-10]], used in its experiments on regularization and early stopping, whose best checkpoint reaches 46.7% robust test error ([[rice2020overfitting]], Figure 4 and Table 2). The run of the source's Figure 1, which reaches 43.2% robust test error shortly after the first learning-rate decay and ends training at 51.4%, is a Wide ResNet with depth 28 and width factor 10 against a ten-step projected gradient descent adversary in an $\ell_\infty$ ball of radius 8/255 ([[rice2020overfitting]], Appendix A). The robust training loss over that run keeps falling.

The source does not exhibit a smaller model. Its experiments are trained convolutional networks on image classification datasets, and no part of the paper derives the effect in a model that can be solved in closed form ([[rice2020overfitting]], Sections 3 and 4). That is the main gap between this topic and the theory of the rest of this hub: the phenomenon is established by measurement, and the source says that why the robust test error turns upward is not fully explained ([[rice2020overfitting]], Section 5).

## Formal statement

The definition below, written from the source's words, fixes the property by the shape of a learning curve over training; the measurements then record it across datasets and perturbation models ([[rice2020overfitting]], Section 3.1).

![[Robust overfitting (definition)]]

The source's main measurement is the gap between the best checkpoint of a run and the model at the end of training, on four datasets and for two perturbation models ([[rice2020overfitting]], Table 1).

![[Robust overfitting occurs across datasets and threat models]]

The rise is not an artefact of one learning-rate schedule: the smoother schedules still show it, and their best checkpoints are worse ([[rice2020overfitting]], Figure 2).

![[Smoother learning-rate schedules still show robust overfitting]]

## Evidence and limits

The practical consequence that the source draws is that early stopping is the strongest simple remedy: choosing the checkpoint by a hold-out validation set recovers the best robust test error of the run without looking at the test set ([[rice2020overfitting]], Section 3.2).

![[Early stopping recovers the best robust checkpoint with a validation set]]

The source also reports that the gain of newer adversarial training algorithms over plain projected gradient descent adversarial training is matched by early stopping: the best checkpoint of the plain method reaches 42.3% robust test error on CIFAR-10, against the 43.4% that TRADES reported for the same adversary ([[rice2020overfitting]], Section 3.2).

The classical and modern remedies for overfitting were tried one at a time, each tuned over its hyperparameter, and none of them ends with a lower robust test error than early stopping ([[rice2020overfitting]], Table 2).

![[No regularizer or augmentation alone matches early stopping]]

The limits of the evidence are those of the experiments. Robust errors are measured with a projected gradient descent attack rather than by exact worst-case search. The datasets are image classification datasets and the networks are convolutional, so the measurements say nothing directly about other architectures or other tasks. The paper is one empirical study: it does not prove that the phenomenon occurs in every adversarially trained network, and it does not identify its cause. The source also reports settings in which the effect is not visible at the end of training: fast gradient sign training with a cyclic schedule and few epochs can converge directly to its best checkpoint, and three of four TRADES configurations show the effect while the fourth, on the smaller network with the shorter schedule, does not ([[rice2020overfitting]], Section A.4).

## Relation to other ideas

Robust overfitting is distinct from [[double descent]], even though both concern a test error that turns. In double descent the test error rises and falls as the size of the model grows; here it rises as training continues at a fixed size. The source varies the width of adversarially trained Wide ResNets and reports that both effects occur at the same time, as effects of different changes to the setup ([[rice2020overfitting]], Section 3.3).

![[Robust overfitting and double descent occur together]]

The contrast with [[benign overfitting]] is sharp. There, a model that interpolates noisy training data can still have a test error close to the best possible; here, continuing to fit the training data under the attack costs robust test accuracy, and the source reports the cost as large: on CIFAR-10 the final model is 8.2 percentage points worse under the attack than its best checkpoint, and on ImageNet the difference is 22.8 points for the $\ell_\infty$ model ([[rice2020overfitting]], Table 1).

Robust overfitting sits inside the larger question of [[robust generalization]]: the robust test error of adversarially trained networks is much higher than their standard test error, and the source's Table 5 shows robust test errors around 47% to 53% where the standard test errors of the same models are around 16% to 23% ([[rice2020overfitting]], Table 5). Early stopping answers when to stop, not why the robust error is high.

The remedies that the source tries belong to older ideas: [[early stopping]] as implicit regularization, and weight decay, data augmentation and semi-supervised learning as further remedies. The source's finding is that in this setting they either fail to remove the rise or over-regularize the model, and that combining semi-supervised data augmentation with early stopping is the only combination it finds that improves on early stopping alone ([[rice2020overfitting]], Section 4).