---
type: concept
summary: "Why adapting a large pretrained model with little data generalizes, and when it distorts pretrained features."
home: "[[Scale and emergence]]"
prerequisites: ["[[Linear regression]]"]
frameworks: []
models: ["[[Linear regression]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Fine-tuning adapts a pretrained model by training all of its weights; in a linear model this can distort the pretrained features and lose accuracy out of distribution, while a representation learned from diverse tasks provably reduces the samples that a new task needs.

Transfer learning trains a model on a large corpus and then adapts it to a smaller downstream task. The two standard ways to adapt it are **fine-tuning**, which trains every weight, and **linear probing**, which freezes the pretrained features and fits a new last layer. Practice usually prefers fine-tuning, because it fits the downstream training data better ([[kumar2022fine]], Section 1). This page is about the theory of what each method does to the features, and about the statistical reason a pretrained representation makes a new task cheap.

Two theories give the shape of the subject. [[kumar2022fine|Kumar et al. 2022]] analyse a two-layer linear model and prove that fine-tuning changes the pretrained features only in the directions the training data span, which can raise the error in the directions they do not span; linear probing keeps those directions intact and can therefore be better out of distribution. [[tripuraneni2020theory|Tripuraneni et al. 2020]] analyse learning a representation from several tasks and prove that, when the training tasks cover it, the representation estimated from all of their samples reduces the new task to learning only its task-specific part.

## Intuition

Write a predictor as a feature extractor followed by a linear head, as [[kumar2022fine]] do (Section 2),

$$f_{v,\Phi}(x)=v^\top \Phi x,$$

where $\Phi \in \mathbb{R}^{\kappa \times d}$ maps the input to $\kappa$ features and $v \in \mathbb{R}^\kappa$ is the head ([[kumar2022fine]], Section 3.1). Pretraining fixes $\Phi_0$; adaptation chooses the head, the extractor, or both. [[Linear probing (definition)|Linear probing]] holds $\Phi_0$ fixed and fits $v$. [[Fine-tuning (definition)|Fine-tuning]] starts from $\Phi_0$ and a head $v_0$, and moves both.

The difference matters because the training data do not cover the input space. Let $\mathcal{S}$ be the row space of the training inputs, of dimension $\rho$. The loss depends on the parameters only through their action on $\mathcal{S}$: the gradient of the training loss with respect to the extractor is zero on $\mathcal{S}^\perp$, which is the observation after Eq. (3.6) of [[kumar2022fine]]. Fine-tuning therefore changes the extractor's action on $\mathcal{S}$ and leaves its action on $\mathcal{S}^\perp$ where pretraining put it. If the head starts far from the true one, it must move a great deal to fit the training data, and the coupled updates move the extractor with it. The result is a head that fits the distorted features of the training distribution but not the less changed features of a shifted one. Linear probing avoids this because it never moves the extractor; its weakness is the opposite one, that a frozen extractor cannot repair features that are wrong for the downstream task.

This suggests the two-step procedure that [[kumar2022fine]] calls LP-FT: probe linearly first to find a good head, then fine-tune from it (Section 3.4). A head that already fits the training data does not have to move far, so the extractor is not pulled away from its pretrained value.

The second theory asks a different question: why does a new task need so few samples? If the tasks share a representation $g$, then the samples of all training tasks estimate $g$, and the new task estimates only its own task-specific function. The training tasks have to be *diverse*, in the sense that they exercise the different directions of the representation; if they all use the same few directions, the other directions are not learned, and a new task that needs them gains nothing from the training tasks ([[tripuraneni2020theory]], Section 3.3).

## The smallest model that shows it

The smallest model in which feature distortion can be seen has one feature and two input dimensions, which is the toy example of [[kumar2022fine|Kumar et al. 2022]] (Figure 2). The true target is $y = w^{\star\top} x$, the training inputs lie along the first axis, so $\mathcal{S}$ is one-dimensional, and the pretrained extractor $\Phi_0$ points at an angle to it.

Linear probing fits the head $v$ so that the composed predictor matches the target on the axis. The predictor then equals the target on $\mathcal{S}$, and off the axis its weight vector is a scalar multiple of the pretrained extractor's row. Fine-tuning instead moves the extractor along the axis while it moves the head, so the composed predictor still matches the target on the axis, but the head has moved away from its linear-probing value: off the axis the predictor is a different scaling of the unchanged perpendicular component of the extractor. Both predictors have zero error on the training distribution, and they differ on the directions outside $\mathcal{S}$, where no training example can choose between them. Which one is better there is decided by which one preserved the pretrained features, and that is linear probing (Figure 2 of [[kumar2022fine]]).

The same model written out gives the objects of the theory ([[kumar2022fine]], Section 3.1). The [[Feature extractor distance|feature extractor distance]] measures how far $\Phi_0$ is from the true extractor $\Phi^\star$. The [[Largest principal angle|largest principal angle]] measures whether the pretrained feature space is orthogonal to $\mathcal{S}$ or to $\mathcal{S}^\perp$. The [[Out-of-distribution risk|out-of-distribution risk]] is the loss on test examples from a distribution that has directions outside the training span. The results below bound that risk in terms of these quantities.

## Formal statement

The first result is the general lower bound of [[kumar2022fine]] on the out-of-distribution error of fine-tuning (Theorem 3.3). It says that the error cannot be small when the initial head is misaligned, unless the pretrained features are already orthogonal to the directions missing from the training data. The bound contains the alignment error $\alpha$ of the initial head and the distance from $\Phi_0$ to $\Phi^\star$.

![[Out-of-distribution error of fine-tuning is bounded below by feature distortion]]

[[kumar2022fine]] compare this bound with linear probing (Theorem 3.5). As the pretrained features approach the true ones, the ratio of the out-of-distribution risks of linear probing and fine-tuning goes to zero, so linear probing is the better of the two out of distribution. The comparison assumes that the in-distribution data lie on a subspace with a density, and that no principal angle is exactly a right angle.

![[Linear probing has lower out-of-distribution error than fine-tuning when the pretrained features are good]]

The comparison reverses in distribution. When the target direction lies outside the row space of the pretrained extractor and the in-distribution subspace is not orthogonal to the span of that row space and the target direction, linear probing cannot fit the training data exactly, while fine-tuning can move the extractor until a head fits it ([[kumar2022fine]], Section 3.3). [[kumar2022fine|Kumar et al. 2022]] prove that fine-tuning then has the smaller in-distribution risk (Proposition 3.6).

![[Fine-tuning has lower in-distribution error than linear probing when the pretrained features are imperfect]]

Between them, the two comparisons of [[kumar2022fine]] say that the method with the lower in-distribution risk is not the one with the lower out-of-distribution risk, under the conditions of each.

With perfect pretrained features the contrast is sharp ([[kumar2022fine]], Proposition 3.7). A random head forces the extractor to move and leaves a positive out-of-distribution error at every time, so early stopping cannot avoid it.

![[Fine-tuning with perfect pretrained features and a random head has positive out-of-distribution error]]

Linear probing, by contrast, attains zero out-of-distribution error with perfect features ([[kumar2022fine]], Proposition A.20), and starting fine-tuning from its head preserves that (Proposition 3.7).

![[Linear probing with perfect pretrained features has zero out-of-distribution error]]

![[A linear-probed head keeps fine-tuning at zero out-of-distribution error with perfect features]]

The second theory is about the samples a new task needs ([[tripuraneni2020theory]], Section 2). The two-stage procedure learns a representation from $T$ training tasks and then fits the new task through the frozen representation. The complexity of the representation is paid for by the training tasks; the new task pays only for the complexity of its own task function (Theorem 3). The condition that makes this work is task diversity: the training tasks must cover the representation, not just a slice of it (Definition 3).

![[Task diversity makes the sample complexity of a new task depend only on its task-specific class]]

## Evidence and limits

The feature-distortion theory comes with experiments on ten distribution shifts, including Living-17, Entity-30, DomainNet, CIFAR-to-STL, FMoW and four ImageNet variants, starting from MoCo-v2, MoCo-TP or CLIP features. Fine-tuning is on average 85.1% accurate in distribution against 82.9% for linear probing, but 59.3% out of distribution against 66.2% ([[kumar2022fine]], Tables 1 and 2). LP-FT reaches 85.7% in distribution and 68.9% out of distribution. The paper also measures the distortion directly: after fine-tuning, the average Euclidean change of the features of Living-17 examples is 0.0188 in distribution and 0.0167 out of distribution, while LP-FT changes them by about a twentieth as much (Section 4.3). Early stopping on out-of-distribution accuracy does not close the gap: linear probing remains better, 67.1% against 61.3% (Section 4.3).

The experiments also locate the boundary of the claim. With a weaker MoCo-v1 checkpoint, 10% worse on ImageNet, fine-tuning is better both in and out of distribution on Living-17 (96% and 71% against 92% and 66%); and on CIFAR-10.1, whose shift is deliberately minute, fine-tuning is better out of distribution (92.3% against 82.7%). Both are the cases the theory excludes: the pretrained features are not good, or the shift is not large ([[kumar2022fine]], Section 4.3).

The theory itself is a linear model with the squared loss, trained by gradient flow, with a well-specified target and orthonormal extractor rows ([[kumar2022fine]], Section 3.1). The lower bound is not always positive, because the feature error and the fine-tuning error can cancel; [[kumar2022fine]] says this cancellation is unlikely but does not rule it out (Section 3.2). The perfect-feature results are there to make the trajectory computable; with imperfect features there is no closed form for the fine-tuning iterates, and the paper says it could not show an upper bound on their out-of-distribution error (Section 3.4). Nonlinear activations, layerwise learning rates and explicit regularization are listed as open questions (Section 6).

The task-diversity bound is for a two-stage procedure that freezes the learned representation on the new task and fits a new task function on top of it, not one that fine-tunes the representation. Its assumptions are a common input distribution across tasks, realizability of the true representation and task functions in the chosen classes, and a bounded Lipschitz loss ([[tripuraneni2020theory]], Assumptions 1 and 2). [[tripuraneni2020theory]] say in their conclusion that extending the analysis to fine-tuning the representation is future work. The two theories are of different objects — fine-tuning in a two-layer linear regression, and a two-stage procedure that freezes a representation in a general function class — though the first names the task diversity of the second as one way to obtain its good pretrained features ([[kumar2022fine]], Section 3.1). This page states them side by side.

## Relation to other ideas

Feature distortion is one instance of what [[kumar2022fine]] call the implicit regularization effect of the initialization (Section 1): fine-tuning and training from scratch optimize the same loss and differ only in their initialization, so the minimum that gradient methods reach depends on where they start. The paper lists extending its analysis to the [[Neural tangent kernel]] regime as a future direction (Section 3.1).

The two-step LP-FT procedure of [[kumar2022fine]] chooses the head by linear probing before fine-tuning, so that fine-tuning moves the extractor less; the source reports that it outperforms fine-tuning and linear probing in and out of distribution (Section 1) and that it beats explicit regularization and a higher learning rate for the head on Living-17 (Section 6). The broader question of [[Representation learning for transfer]] — when a representation learned on other tasks helps, and how many tasks it takes — is the subject of [[tripuraneni2020theory]], whose task-diversity bound is one answer and makes the diversity of the training tasks a quantity that enters the sample complexity.

What the linear theory does not cover is the regime in which the extractor and the head are trained with different learning rates, or in which the network is deep and nonlinear. [[kumar2022fine]] lists these as open (Section 6), and so does this page: no statement here says how the tradeoff behaves in a deep network, beyond the experiments on ResNet-50 and ViT-B/16 that the paper reports.

## Research on this topic

No original research on this page yet.