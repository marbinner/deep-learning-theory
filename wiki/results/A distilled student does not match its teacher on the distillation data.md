---
type: result
summary: On CIFAR-100 a ResNet-56 student distilled from a ResNet-56 teacher agrees with it on 95% of the distillation inputs but on fewer than 80% of fresh ones, although the two have the same capacity.
rigor: empirical
provenance: published
source: "[[stanton2021does]]"
locator: "Section 6.1"
assumes: ["[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[Knowledge distillation (definition)]]", "[[Rectified linear activation]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization]
architectures: ["[[Convolutional networks]]"]
about: ["[[Knowledge distillation]]"]
review: draft
---

On [[CIFAR-100]], a ResNet-56 student distilled from a ResNet-56 teacher, on the CIFAR-100 training set enlarged by 50,000 images from a GAN trained on CIFAR-100, agrees with the teacher on 95% of the distillation inputs and on fewer than 80% of the test inputs. The student and the teacher have the same architecture and the same number of parameters, so the student has the capacity to match the teacher.

```quote
In Figure 1 we presented an experiment distilling ResNet-56 networks on CIFAR-100 augmented with synthetic GAN-generated images.
We saw that enlarging the distillation dataset leads to improved teacher-student agreement on test, but the agreement remains relatively low (below $80\%$) even for the largest distillation dataset that we considered.
In Figure 5 (left panel), we report the teacher-student agreement for the same experiment,
but now on the distillation dataset.
We now observe the opposite trend: as the distillation dataset becomes larger, it becomes more challenging for the student to match the teacher.
Even when the student has identical capacity to the teacher, the student only achieves $95\%$ agreement with the teacher when we use $50k$ synthetic images for distillation.
```

## Method

The teacher is a ResNet-56 trained on CIFAR-100; the student is a ResNet-56 trained on the teacher's soft outputs, with no hard labels: the paper sets the weight of the hard-label term to zero in every experiment of its main text, so that its objective is the highest-fidelity student it can produce, and varies the temperature. The paper notes that the literature usually takes that weight above zero, and ablates it above zero in its Appendix C.5. The distillation set is the CIFAR-100 training set, enlarged by images from an SN-GAN trained on CIFAR-100. The students are trained for 300 epochs with stochastic gradient descent with Nesterov momentum 0.9, a batch size of 128, weight decay $10^{-4}$ and a cosine-annealed learning rate. Agreement is the fraction of inputs on which the student's most probable class is the teacher's. The paper reports that training longer and switching the optimizer do not close the gap: in a self-distillation of a ResNet-20 on CIFAR-100, SGD with momentum reaches 83.3% agreement on the distillation set after 5,000 epochs, against 78.95% after 300, and in runs of 1,000 and 5,000 epochs without weight decay, switching from SGD to Adam only reduced fidelity. The paper says that the student is randomly initialized, and does not give the distribution.

## Remarks

- The paper distinguishes *fidelity*, the agreement of the student with the teacher, from *generalization*, the accuracy of the student on the task, and measures both. Its finding is that they need not move together: in self-distillation the student's test accuracy can be higher than the teacher's, which is possible only because the student does not match the teacher.
- The paper reports the opposite outcome for a LeNet-5 self-distilled on MNIST, where agreement reaches 99% once the distillation set is large enough, and it reports low fidelity also for ImageNet and for text classification in its appendix. The condition on the data that the page records is CIFAR-100; the paper's other datasets were not made conditions of this statement.
