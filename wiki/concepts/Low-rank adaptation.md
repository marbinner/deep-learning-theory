---
type: concept
summary: Fine-tuning that freezes a pretrained model and trains only a low-rank update to its weight matrices, what such an update can represent, and how its two factors train.
aliases: [LoRA]
home: "[[Scale and emergence]]"
prerequisites: ["[[Transformers]]", "[[Intrinsic dimension]]"]
frameworks: []
models: ["[[Deep linear network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Freezing a pretrained weight matrix and training only a low-rank product added to it gives a fine-tuning procedure whose update can represent any target network of the same width and at most the depth of the frozen one, at a rank set by the layer-wise rank gaps and the ratio of the depths, and whose two factors need different learning rates to both contribute at order one in the limit of large width.

**Low-rank adaptation** (LoRA) is a parameter-efficient fine-tuning method: the pretrained weights stay fixed, and each adapted weight matrix receives a trainable update that is a product of two matrices whose inner dimension, the rank, is much smaller than either dimension of the weight. The method was introduced by Hu et al. [[hu2021lora]] as an alternative to updating all the parameters of a large pretrained model. It belongs with the methods that adapt a model by training a small set of new parameters, and it differs from adapter layers and prefix tuning in that the update can be merged into the frozen weight before deployment, which the paper says leaves inference latency unchanged [[hu2021lora]].

The theory of the method answers two questions. The first is what a rank-$r$ update can represent: whether a frozen network can be made equal to a target network by choosing the two factors, and at which rank. The second is how the two factors train: they enter the product asymmetrically, and the paper that analyses their learning rates finds that one learning rate for both is not enough in the limit of large width [[hayou2024lora]].

## Intuition

The construction rests on a hypothesis about the change of the weights during adaptation. The paper motivates it by the low intrinsic dimension of pretrained models, citing Li et al. and Aghajanyan et al., and hypothesizes that the change in weights during adaptation also has a low intrinsic rank [[hu2021lora]]. If that holds, the update of a weight matrix can be stored and trained through two much smaller matrices.

![[Low-rank adaptation (definition)]]

For a weight matrix with $m$ rows and $d$ columns, the two factors of the update have $r(m + d)$ entries instead of $m d$, and the update itself is $\frac{\alpha}{r} U V$. The rank $r$ is the only new size, and at small $r$ the update is constrained to a low-rank set; the paper says that setting $r$ to the rank of the pretrained weight matrix roughly recovers the expressiveness of full fine-tuning, and does not prove it. The definition also fixes the initialization: the first factor starts at zero, so the adapted model starts as the pretrained model.

The saving is largest when the weight matrix is large and the rank is small. The paper reports that on GPT-3 175B, with rank four and only the query and value projections adapted, the checkpoint is about 10,000 times smaller than the full model's checkpoint is, from 350GB down to 35MB [[hu2021lora]]. The construction does not change the architecture: the adapted layer computes the frozen output plus the scaled product, and the product can be added to the frozen weight before inference [[hu2021lora]].

## The smallest model that shows it

The smallest setting in which the rank constraint can be read exactly is a deep linear network adapted to a linear target. The network computes a product of $L$ weight matrices, and each adapted layer adds a rank-$r$ matrix to its weight. The difference between the adapted product and the frozen product is a sum of $L$ terms, each containing one rank-$r$ update and products of the other weight matrices, so it has rank at most $rL$. The best that rank-$r$ adapters can do is therefore the best rank-$rL$ approximation of the difference between the target matrix and the frozen product.

![[Low-rank adaptation of a deep linear network reaches the best low-rank approximation]]

The lemma makes the trade-off explicit. The error of the best rank-$r$ adapters is the $(rL+1)$-th singular value of $E$, the difference between the target matrix and the product of the frozen matrices. The error is zero once $rL$ reaches the rank of $E$: a difference of rank $k$ needs a rank of only $\lceil k / L \rceil$ per layer, because the $L$ layers share the work. The rank each layer needs is therefore set by the rank of $E$ and by the depth; the paper does not say how the rank of $E$ behaves when the target and the frozen network are unrelated.

The linear case also shows what the rank constraint costs. A single layer adapted at rank $r$ can represent only rank-$r$ updates; a deep network can represent a rank-$rL$ update, but only as a sum of $L$ rank-$r$ terms, one per layer. The paper's construction is not a training algorithm: it chooses the adapters from the singular value decomposition of $E$, and the lemma says which error is achievable, not which error training reaches.

## Formal statement

The same construction extends to fully connected ReLU networks. The frozen network is partitioned into blocks of consecutive layers, one block for each layer of the target, and each block is adapted as the linear case adapts one layer. The rank needed is the largest rank of a block's difference, over the number of frozen layers each target layer is given, rounded up.

![[Low-rank adaptation of a fully connected ReLU network matches any smaller target]]

For random weight matrices the rank gap of a block is its width with probability one — this wiki's reading of Corollary 4, which the paper states as a rank of the width over the layers per block for weights drawn from continuous distributions — so the threshold becomes the width divided by the number of frozen layers used per target layer, which is the width times the depth of the target over the depth of the frozen network [[zeng2024expressive]]. The theorem requires the frozen network to be at least as deep as the target, and it adapts the biases as well as the weight matrices. It is exact on a bounded input set, not only on a sample.

The theorem is a statement about which adapters exist. The paper says explicitly that it studies expressive power and excludes optimization and generalization [[zeng2024expressive]]. A reader should therefore not read the threshold as the rank that training will find, nor as a prediction of the accuracy of a finetuned model.

## Evidence and limits

The paper that introduced the method also reports experiments with very small ranks. On GPT-3 175B, adapting both the query and value projections with a rank-one update reaches validation accuracy close to that of higher ranks on two tasks, while adapting the query projection alone needs a larger rank.

![[A rank of one suffices to adapt the query and value projections of GPT-3]]

The paper reads the result as evidence that the update has a small intrinsic rank, and supports it with the overlap of the subspaces learned at rank eight and at rank sixty-four, where one direction is shared [[hu2021lora]]. The finding is about the two datasets and the model it was measured on. The paper says it does not expect a small rank to work for every task or dataset, and gives adapting to a different language as a case in which a larger rank could be needed [[hu2021lora]].

The second question, how the two factors train, has an exact answer only in a toy model. The two factors enter the product asymmetrically: the gradient with respect to one factor is proportional to the other, so at the first step only the factor that starts at zero moves [[hayou2024lora]]. The paper analyses a linear model with a rank-one adapter and shows that one learning rate for both factors cannot make both contribute a change of order one as the width grows, while a learning rate for the second factor of order one and for the first of order the inverse of the width does.

![[A larger learning rate for the second adapter matrix makes low-rank adaptation efficient]]

The exact statement is for the linear model, one sample and gradient descent. The paper extends it to general architectures and to Adam in Section 4, whose Theorem 1 it labels informal and whose proof it calls non-rigorous, and says the results of that section are of physics-level rigor [[hayou2024lora]]. The paper's practical proposal is to fix the ratio between the learning rates of the two adapter matrices — the paper writes them as `\eta_B` and `\eta_A` — and tune only one of them; it reports improvements of 1% to 2% in performance and up to about twice the finetuning speed at the same computational cost on the models and tasks it tried, and says the best ratio depends on the architecture and the task [[hayou2024lora]].

The page therefore separates three things. The linear lemma and the ReLU theorem say which low-rank adapters exist and at which rank, under conditions on the frozen and target networks. The GPT-3 experiments report that rank one sufficed on two tasks [[hu2021lora]]. The training analysis says that the two factors need different learning rates in the limit of large width, in a model where the analysis is exact. None of the three says that gradient descent on a real network finds the adapters of the existence theorems, and the paper that proves the theorems excludes optimization from its scope [[zeng2024expressive]].

## Relation to other ideas

Low-rank adaptation is one of several ways to restrict what fine-tuning changes. [[SubLoRA]] composes it with training in a random linear subspace: the update from a random initialization is a low-rank product applied to a projection into a subspace, and the composition is used to pretrain GPT-2 variants whose weights compress to a few bits [[lotfi2024languagemodels]]. [[Random linear subspace training]] restricts the parameters to an affine subspace of a fixed dimension, which is a different constraint: the trained parameters are coordinates in a subspace, not a low-rank product added to each weight.

The motivation from intrinsic dimension is the subject of [[Intrinsic dimension]]. The paper that introduced low-rank adaptation cites the low intrinsic dimension of pretrained models as its motivation, and the rank is the parameter that trades the size of the update against its expressive power [[hu2021lora]].

The comparison with other adaptation methods is part of the original paper. It reports that low-rank adaptation performs on par with or better than full fine-tuning on [[RoBERTa]], [[DeBERTa]], GPT-2 and GPT-3, and that on GPT-3 it outperforms adapter tuning and prefix tuning at comparable or smaller numbers of trainable parameters [[hu2021lora]]. Adapter layers add computation at inference, and prefix tuning reserves part of the sequence length [[hu2021lora]]. The low-rank update is merged into the frozen weight before deployment, which the paper says leaves inference latency unchanged [[hu2021lora]]; unlike the two methods above it adds no tokens to the input, the product being multiplied with the same input as the frozen weight [[hu2021lora]].

The page [[Fine-tuning theory]] is planned and does not exist yet; this page does not treat when finetuning a pretrained model generalizes to a new task, nor how the pretrained features are distorted by the adaptation. The paper that introduced the method says that how features learned in pretraining are transformed to do well on a downstream task remains unclear [[hu2021lora]].
