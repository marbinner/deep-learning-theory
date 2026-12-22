---
type: concept
summary: "How self-supervised methods without negative examples avoid collapsing to a constant, and what is proved about the stop-gradient, the predictor and the penalties that replace the negatives."
home: "[[Feature learning]]"
prerequisites: ["[[Contrastive learning theory]]", "[[Gradient flow (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A non-contrastive method drops the negative pairs that contrastive learning uses to keep different inputs apart, and the question is why its representation does not collapse to a constant. In the linear model of [[tian2021dynamics]], the answer is the stop-gradient and the predictor: removing either makes the online weights decay to zero, while the predictor and the online network balance each other under weight decay. Having both does not rule collapse out. With weight decay, zero stays stable in the reduced form of that linear model. It is also a stable end point of training in the model of [[arbel2026peira]], with arbitrary encoders and a linear predictor that is always at its optimum. In both, the start decides whether it is reached. The other route, an explicit variance or covariance penalty on the batch, constrains the optimum of the loss instead of the dynamics, and is analysed in closed form for VICReg and Barlow Twins by [[balestriero2022]].

**Non-contrastive self-supervised learning** is representation learning from positive pairs alone. Two augmented views of the same input are embedded, and the loss asks that their embeddings agree; unlike the [[InfoNCE loss]] of [[Contrastive learning theory]], it has no term that pushes the embeddings of different inputs apart. [[tian2021dynamics]] names BYOL and SimSiam as the non-contrastive methods that reach strong representations without negative pairs, and asks why they do not learn the constant representation, which is a minimizer of their loss. The answer it gives is a statement about the dynamics of a bias-free linear model: the stop-gradient holds the target branch fixed, and the predictor gives the online weights a direction in which to grow, so the source finds that the zero solution is escaped rather than reached, under its simplified setting. That escape is found without weight decay. With it, small starts are drawn back to zero (Section 3.2 of the source). For arbitrary encoders and an idealized predictor, [[arbel2026peira]] proves where training ends when both ingredients are present: it converges from every start to a representation made of directions that the two views share, and some of the stable end points are collapsed. The methods that replace the missing negatives with penalties on the batch, VICReg and Barlow Twins, are analysed by [[balestriero2022]] as spectral embedding methods, through the closed form of their optima.

## Intuition

The loss of a non-contrastive method asks only that two views of one input embed similarly. A representation that maps every input to the same vector satisfies this exactly, and so does a representation that keeps the information that distinguishes inputs: the value of the loss does not tell the two apart. [[tian2021dynamics]] makes this the starting point of its analysis: the question is not what the loss prefers but which of its minimizers the training dynamics reaches, and in its linear model the collapsed minimizer is a fixed point of the dynamics, not the only one.

What pulls the dynamics away from the collapsed fixed point is the asymmetry between the two branches. The target branch is held constant by the stop-gradient, and the prediction branch carries the predictor. In the fixed-point analysis of Appendices D.1 and D.3 of [[tian2021dynamics]], a fixed point satisfies the sufficient conditions that equate the predictor composed with the online weights and the correlation of one augmented view to the target composed with the correlation between two augmented views, with the online weights equal to the target weights; in the reduced dynamics of Appendix D.4, the source reads the two weights as cooperatively amplifying each other to escape the collapsed solution, after which the slower target network follows. Without the predictor the fixed-point equation has a non-collapsed solution only when the relation between the two views' covariances has an eigenvalue one, and under additive scrambling the source notes that its eigenvalues are below one, so the zero solution is the stable one. Without the stop-gradient the update is a linear contraction whose matrix is positive semi-definite, and the weights decay to zero whenever its smallest eigenvalue stays above a positive constant, which the source proves as its Theorem 2.

The pull can also be too weak. The predictor is fitted to the embeddings as they are. If these are small compared with the penalty on them, the fitted predictor is small, the gradient that would make the embeddings grow is smaller still, and the penalty wins. So with a penalty there is a threshold. A direction that starts below it fades, and one that starts above it grows, provided that it is correlated strongly enough across the views. [[tian2021dynamics]] derives such a threshold for each mode of its linear model (Section 3.2 of the paper), and the section on what training converges to has it for arbitrary encoders.

The asymmetry has to be maintained, and this is where the exponential moving average and the weight decay of the practical methods enter. The target network of BYOL is a slow copy of the online network, while SimSiam copies it directly; [[tian2021dynamics]] shows that weight decay ties the outer product of the online weights to that of the predictor, up to a term fixed at initialization that decays. The source's experiments on STL-10 and CIFAR-10 vary these ingredients — the predictor's relative learning rate, the EMA rate, the weight decay — and read the changes in downstream accuracy as evidence for the predicted effects (Sections 3 and 4 of the paper).

The second family avoids the problem by putting the missing statistics back into the loss. VICReg adds a variance term and a covariance term on the batch of embeddings, and Barlow Twins asks the cross-correlation matrix of the two branches' embeddings to be the identity; [[balestriero2022]] writes both losses in one notation (Section 2) and analyses their optima. Their losses do not rely on an asymmetry between the branches: the penalty is on the batch, and a constant representation is not a minimizer of either loss.

## The smallest model that shows it

The smallest model in which the source's mechanism can be seen exactly is a bias-free linear online network with a linear predictor, trained on the squared distance between the prediction for one view and the embedding of the other. This is the model of [[tian2021dynamics]], and it is the non-contrastive counterpart of the [[Linear contrastive embedding model]]: one linear map, two views, and no negatives.

![[Linear self-supervised model with a predictor]]

The loss is the squared distance between the predicted embedding of one view and the target embedding of the other, with the target held constant. Its value is the same with and without the stop-gradient; only the gradient differs, which is what makes the stop-gradient a statement about the dynamics rather than about the objective.

![[Stop-gradient prediction loss]]

Two ablations of this model isolate the ingredients. Removing the stop-gradient makes the gradient a linear map with a positive semi-definite matrix, and, whenever the smallest eigenvalue of that matrix stays above a positive constant, the weights decay to zero; the source proves this as its Theorem 2.

![[Removing the stop-gradient collapses the linear self-supervised model]]

Removing the predictor instead — setting it to the identity — leaves a linear decay with a positive-definite matrix whenever the weight decay rate is positive, and the weights decay to zero as well.

![[Removing the predictor collapses the linear self-supervised model]]

The predictor is therefore necessary but not sufficient on its own: it is the pair of the predictor and the stop-gradient that the source finds essential. What the predictor does to the online weights is stated by the balancing identity, which holds for any data and any initialization, and in which the term fixed by the initialization fades under weight decay.

![[Weight decay balances the predictor and the online network]]

The identity is not a statement that the representation is useful: it says that the geometry of the online embeddings and that of the predictor's output are tied. The source uses it to argue that the predictor cannot carry the match between the branches alone, and that what the predictor learns the online network learns too (Theorem 1 and its discussion).

## Formal statement

The formal statements are the notes embedded above and below. In the linear model of [[tian2021dynamics]], the gradient flow of the loss is written in closed form, and the two ablations are theorems about that flow:

- With the target held constant and a predictor present, the update rules balance the online and predictor weights ([[Weight decay balances the predictor and the online network]], Theorem 1 of the source).
- Without the stop-gradient, the vectorized online weights follow a linear flow with a positive semi-definite matrix, and they tend to zero when its smallest eigenvalue stays positive ([[Removing the stop-gradient collapses the linear self-supervised model]], Theorem 2).
- Without the predictor, the online weights follow a linear decay with a positive-definite matrix when the weight decay is positive and tend to zero ([[Removing the predictor collapses the linear self-supervised model]], the remark after Theorem 2).

The source goes further under three simplifying assumptions of its Section 3 — a target proportional to the online network, isotropic data and augmentation, and a symmetric predictor — where it reduces the dynamics to a decoupled system and analyses the roles of the EMA, the relative learning rate and the weight decay (Section 3.2 of [[tian2021dynamics]]). Under the same assumptions, and a bound on the smallest eigenvalue of the matrix that governs the commutator of the predictor and its input correlation, it proves that the two align in eigenspace (Theorem 3 of the source).

The theorems are about the dynamics of a linear model. Barlow Twins takes the other route: its loss is a function of the two branches' embeddings alone, and the relation between the examples fixes which rows are positive pairs.

![[Relation matrix]]

![[Barlow Twins loss]]

A global minimizer of that loss is a statement about the optimum rather than about the dynamics, and its rank is set by the relation matrix together with the two dimensions:

![[The optimal Barlow Twins representation has rank at most the rank of the relation matrix]]

## What training converges to

The theorems so far say what goes wrong when an ingredient is removed. With both present, the analysis of the linear model already shows that collapse can still happen. Under the three assumptions of its Section 3, and once the predictor and the correlation of its inputs share their eigenvectors, each mode of the model follows an equation of its own. With weight decay, and for a fixed ratio of the target to the online network, this equation has two stable points, zero and a larger one, and an unstable point between them. Above a threshold of the weight decay only zero is left (Section 3.2 of [[tian2021dynamics]]).

Where training ends for general data and general encoders is answered in a model with a different simplification. The two encoders are not linear. They may be any functions, one for each view. The predictor is linear and does not train: at every instant it is the ridge regression of each view's embedding on the other's. The gradient is stopped at the target, as in SimSiam ([[Self-distillation flow with an optimal linear predictor]]).

What can be learned in this model is fixed by the [[Nonlinear canonical correlations of two views|canonical directions]] of the two views: pairs of a function of the one view and a function of the other that are correlated with each other and with no other pair. Because of the stopped gradient, the update is in general not the gradient of any objective. It still has a function that never increases, a Lyapunov function, and this is what makes convergence provable:

![[Self-distillation with an optimal linear predictor has a Lyapunov function and converges from every start]]

Training settles from every start, and what it settles on are canonical directions whose correlation is above a threshold set by the penalty. The theorem leaves open which of them, and how many. That is a question of stability:

![[Collapse is a stable equilibrium of self-distillation with an optimal linear predictor]]

So, apart from starts that lead to an unstable point, the model learns leading directions or nothing, and nothing in the update forces it to learn all of them. There is a second way to collapse. The second moments are not centred, so the constant function is the first canonical direction, with correlation one. An end point that holds this direction alone gives every input the same vector. Together with the two ablations this gives a sharper answer to the question of this page. Without the predictor or without the stop-gradient the weights of the linear model decay to zero, under the conditions of those results. With both ingredients and a penalty on the size of the weights or of the embeddings, collapse is one of several stable outcomes.

The same paper proposes to change the objective instead of the update. The [[PEIRA objective]] rewards a large trace of the optimal predictor and penalizes large embeddings, and its gradient goes through both branches. [[The only stable equilibria of the PEIRA gradient flow are its global minimizers]], and these hold as many leading directions as the penalty and the embedding dimension allow. Zero is a saddle there, not an attractor, for every penalty below one, although a penalty close to one leaves only the constant direction. Like the losses of VICReg and Barlow Twins this puts the protection against collapse into the objective. What is added is a statement about the dynamics, and not only about the optimum.

## Evidence and limits

The evidence for the role of the stop-gradient and the predictor is a proof about a linear model, and the source is explicit that the model is a simplification. The dynamics are those of gradient flow in the limit of large batches and small learning rates; the network has one bias-free linear layer; and the theorems either set the target equal to the online network, as in SimSiam, or take it to be a fixed multiple of it, as the simplified analysis of Section 3 assumes. The balancing identity needs neither: it holds for any dynamics of the target network. Nothing in [[tian2021dynamics]] proves that a deep network trained by stochastic gradient descent follows the same path, and the paper's own discussion of the two-layer predictor with BatchNorm and ReLU is an intuition rather than an analysis (Section 5 of the source).

The conditions of the collapse theorems are conditions on the trajectory, not on the data. Theorem 2 assumes that the smallest eigenvalue of its update matrix stays above a positive constant over time ([[Lower bound on the smallest eigenvalue of the update matrix]]); the remark on the model without a predictor needs only that the augmentation covariance plus the weight decay is positive definite, which any positive weight decay rate gives. The balancing identity, by contrast, needs no condition on the data or the initialization, only the two update rules and the weight decay (Theorem 1 of [[tian2021dynamics]]).

The convergence theorem of [[arbel2026peira]] drops the linear encoders and has idealizations of its own. The expectations are those of the population, time is continuous, the predictor is exact at every instant, and the encoders are arbitrary functions and not networks. Convergence is a limit without a rate. The source lists what a guarantee for a real run would have to control at once: steps of finite size, second moments estimated from mini-batches, the bias and noise of their moving averages, and networks in place of functions (its Section 7). This is open. For a target that is a moving average, as in BYOL, the source has the same equilibria and leaves convergence and stability open (Section 4.1, footnote 2).

The Lyapunov function and the predictor depend on the encoders through two matrices of the size of the embedding, the second moment within the views and that across them. This does not make the two matrices a closed state. An original note of this wiki shows that [[Self-distillation with an optimal linear predictor closes on a Gram matrix of the encoders and not on two second moments|a larger matrix follows an equation of its own, and that these two in general do not]]. That note covers steps of finite size too, but only with the exact predictor.

The paper compares this picture with a network in one experiment. [[Self-distillation of a ResNet-18 on CIFAR-10 ends with a low effective rank at four initialization scales]], in the version of self-distillation that the authors ran as a baseline. They call this consistent with the theorem. The theorem does not predict the measured ranks, and the baseline is not BYOL or SimSiam as published.

What [[tian2021dynamics]] measures is downstream accuracy after linear evaluation, on ResNet-18 and ResNet-50 backbones, on STL-10, CIFAR-10 and ImageNet. The ablations vary the predictor's relative learning rate, the EMA, the symmetry of the predictor and the weight decay; the paper reports that the qualitative predictions of the linear model carry over, and that its DirectPred method, which sets the predictor from the estimated correlation matrix of its inputs instead of training it, matches a two-layer nonlinear predictor at 300 epochs on ImageNet (Section 4 and Table 9 of the source). These are experiments about the practical methods, not tests of the theorems, whose assumptions the networks do not meet.

The closed-form results of [[balestriero2022]] for VICReg and Barlow Twins characterize the global optima of the losses on a fixed dataset, not the training dynamics: they say what representation the loss ranks first, and not that gradient descent reaches it, nor that a trained network behaves as its optimum does. For VICReg the source reports that gradient descent reaches the optimum (Figure 6 of that paper), and for Barlow Twins that the rank of the learned representation matches the rank of the relation matrix (Figure 9); both are experiments, and neither is a proof that a trained network is described by the optimum.

## Relation to other ideas

- [[Contrastive learning theory]] is the other half of self-supervised representation learning: negatives keep different inputs apart, and [[Dimensional collapse]] is the failure that remains when the representation keeps a subspace but not the full space. A non-contrastive method has no negatives, so collapse to a constant is the failure it has to avoid, and the stop-gradient and the predictor are what [[tian2021dynamics]] finds doing the work.
- [[Data augmentation theory]] is where the invariance comes from: the loss asks two views to agree, and what the views have in common is decided by the augmentation. In the linear model the augmentation enters the gradient through two covariance matrices, the covariance of the data and the covariance of the augmented view around it (Section 2 of [[tian2021dynamics]]).
- [[Implicit bias of gradient descent]] and [[Learning dynamics of deep linear networks]] are the general theory of what a linear model's gradient flow selects; the balancing identity of [[tian2021dynamics]] is the non-contrastive counterpart of the balancing that appears in deep linear networks and matrix factorization, which the source cites.
- The spectral view of [[balestriero2022]] places the non-contrastive losses beside canonical correlation analysis and Laplacian eigenmaps, and its closed forms tie the rank of the representation to the rank of the relation matrix of the dataset. In [[arbel2026peira]] canonical correlation analysis appears again, with arbitrary functions of the views, as what self-distillation converges to.
- Two open problems start here. [[Partial collapse in self-supervised learning]] asks whether the joint law of the views predicts which directions disappear; for the idealized flow above the canonical correlations, the penalty and the start answer it. [[Asymmetry between teacher and student]] asks what a moving-average target adds to a stopped gradient, which that theory does not reach.
