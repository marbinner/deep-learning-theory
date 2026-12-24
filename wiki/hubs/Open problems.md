---
type: hub
aliases: [Open problems in deep learning theory]
summary: Research questions in deep learning theory, with starting points for investigating them.
symbol: '\overset{?}{=}'
lists: open-problem
---

An article on a problem explains what is known and what would settle it. The first table below lists the problems that have an article, with what the wiki has on each. The sections after it list every problem by topic, each topic with background reading: a red link marks an article that nobody has written, and a good first step on one is to check which cases recent work has settled. The conjectures that nobody has proved or refuted follow at the end.

## Feature discovery

[[Feature learning after one gradient step]] · [[Staircase functions]] · [[Hierarchical learning and backward feature correction]]

- [[Feature learning in deep non-linear networks]] — When can a deep network learn a target from fewer examples than kernel methods with fixed random features?
- [[Role of depth in feature learning]] — When does depth help SGD learn a target that a shallow network can also represent efficiently?
- [[Feature discovery under competition]] — When two features each predict the label, can learning the stronger one prevent SGD from ever finding the other?
- [[Learning order from the data distribution]] — Can a statistic computed before training predict the order in which a network learns several correlated features?
- [[Reuse of intermediate features]] — When does SGD learn a shared subfunction once and reuse it across tasks, and how many examples does that save?
- [[Recovery of hidden groups of variables]] — In a hierarchical target with noisy group labels, when can a network recover which inputs feed the same hidden function?
- [[Late discovery of a weak feature]] — After a network fits the training data, what gradient signal can still reveal a feature that predicts unseen examples?
- [[Learning unknown symmetries]] — When can a network discover a symmetry from examples with the same sample complexity as a network built to respect it?
- [[Reversal of spectral bias]] — On which input distributions does learning the features let a high-frequency component of the target emerge before a low-frequency one?

## Tractable models of learning

[[Multi-index models]] · [[Sparse parity]] · [[Teacher-student setup]]

- [[Sparse parity with small batches]] — How many uniform examples does a fully connected ReLU network need to learn a sparse parity by ordinary SGD with batch size one?
- [[Learning the last hidden direction]] — In a multi-index model, how does recovering one direction change the sample threshold for recovering the next?
- [[Data reuse in multi-index learning]] — At a fixed number of gradient evaluations, when does a second pass through the same examples beat a pass through fresh data?
- [[Mismatched teacher and student widths]] — If the student has fewer units than the teacher, which teacher features does gradient descent combine and which does it discard?
- [[Robustness of the information exponent]] — Which departures from Gaussian inputs change the time SGD needs to align with a hidden direction in a single-index model?
- [[Learning rare branches of a hierarchy]] — In a random hierarchy model with unequal branch probabilities, when does learning common branches reduce the samples needed for rare ones?
- [[Computational cost of weak recovery]] — In tensor PCA, how much initial correlation with the planted direction lets gradient descent reach the statistical recovery threshold?

## Statistical and computational limits

[[Computational-statistical gaps]] · [[Statistical query lower bounds]] · [[Replica method]]

- [[Detection versus learning a predictor]] — For which multi-index targets can a low-degree polynomial detect a signal with far fewer examples than it needs to predict a new label?
- [[Sample threshold for a gradient algorithm]] — When can plain SGD on a two-layer network match the best known polynomial-time sample complexity for learning a Gaussian single-index model?
- [[Finite precision and statistical query bounds]] — How accurately must a statistical query oracle answer to simulate a full training run that reuses the same examples over many epochs?
- [[Trading memory for examples]] — How much streaming memory does an algorithm need to match the sample efficiency of a learner that can revisit every example in a noisy parity problem?
- [[Finite-size rounding of learning transitions]] — In a committee machine, how does the width of the transition from unlikely to likely recovery scale with input dimension?
- [[Exactness of replica predictions]] — For which non-Gaussian input distributions can the replica prediction for the test error of a two-layer teacher-student model be proved?

## Expressivity and computation

[[Depth separation]] · [[Expressivity of transformers]] · [[Circuit complexity of transformers]]

- [[Depth separation with bounded precision]] — Which depth separations for smooth targets survive rounding every weight and intermediate activation to a fixed number of bits?
- [[Approximation with stable intermediate layers]] — How much width does a deep ReLU network need to approximate a compositional function if perturbations must stay small at every layer?
- [[Depth and precision in attention]] — How does the depth needed to follow a chain of pointers grow when both numerical precision and the number of cached tokens are bounded?
- [[Cost of replacing attention heads]] — Which functions of a sequence require many attention heads in parallel even if a single head has the same total width?
- [[Memory for selective recall]] — How many bits of recurrent state are needed to retrieve a requested item from a stream of correlated key-value pairs at a given error rate?
- [[Cost of shared weights across layers]] — How much extra width or computation does a looped transformer need to simulate a transformer with different weights at each layer?
- [[Computation with noisy intermediate tokens]] — Which algorithmic tasks retain a provable advantage from intermediate tokens when each token has a small probability of error?

## Inductive bias of architectures

[[Inductive bias of convolution]] · [[Equivariant networks]] · [[Expressivity of graph neural networks]]

- [[Approximate equivariance and sample size]] — At what sample size does the bias from enforcing an imperfect symmetry outweigh the reduction in estimation error?
- [[Locality versus weight sharing]] — How does the number of examples needed to learn a repeated motif change when a network has local connections, shared weights or both?
- [[Patch size and spatial detail]] — For images with structure at several scales, which patch size minimizes prediction error at a fixed attention budget?
- [[Information flow across graph bottlenecks]] — How wide must a message-passing network be to recover a distant signal across a narrow cut in a noisy graph?
- [[Graph rewiring without loss of locality]] — Which added edges improve long-range prediction while preserving the ability to distinguish nearby neighborhoods?
- [[Extrapolation to larger graphs]] — What local statistics of training graphs suffice to predict when a learned message-passing rule will work on larger graphs?
- [[Routing in mixtures of experts]] — When does a learned router partition inputs by the computation they need even when a simpler partition balances the load equally well?

## Recurrent networks and memory

[[Chaos in recurrent networks]] · [[Modern Hopfield networks]] · [[Deep equilibrium models]]

- [[Training near the onset of chaos]] — Does the gain that maximizes memory of a past input also minimize the examples needed to learn a delayed nonlinear response?
- [[Formation of stable memory states]] — What determines whether training a recurrent network on a delayed recall task creates distinct attractors or one slowly drifting trajectory?
- [[Memory capacity for correlated patterns]] — How many clusters of memories can an associative network store while reliably retrieving individual patterns within each cluster?
- [[Retention under continual writes]] — How does the distribution of time between repeated inputs determine how long a learned recurrent update preserves a rare event?
- [[Selection among multiple fixed points]] — When an equilibrium network admits several stable states for one input, how does the solver's starting point shape the function learned during training?
- [[Accuracy of truncated recurrent gradients]] — How far back must one differentiate to recover the direction of the full gradient when rare transitions carry most of the learning signal?

## Implicit regularization

[[Implicit bias in matrix factorization]] · [[Implicit regularization of SGD]] · [[Optimizer-dependent implicit bias]]

- [[Implicit bias beyond homogeneous models]] — Among solutions that fit the data, which does gradient descent favor in networks with normalization, skip connections or attention?
- [[Initialization and rank selection]] — For which matrix sensing operators can two initializations of the same norm lead gradient flow to interpolants of different ranks?
- [[Step size and solution selection]] — When do two stable step sizes lead gradient descent from the same initial weights to different limiting predictors?
- [[Implicit bias of momentum]] — For which nonlinear regression tasks do gradient descent with and without momentum select different interpolants at matched effective step size?
- [[Selection by minibatch noise]] — Which properties of the gradient noise determine where SGD spends time along a curved set of minima?
- [[Order of limits in weight decay]] — When do taking training time to infinity and taking weight decay to zero give different classifiers?
- [[Normalization and effective regularization]] — Can a learning rate schedule reproduce the effect of weight decay on the learned features of a partially normalized network?
- [[Implicit bias after pretraining]] — What property of the pretrained weights decides which interpolating solution gradient descent selects on a new task?

## Training dynamics and instabilities

[[Hessian spectrum]] · [[Catapult mechanism]] · [[Loss spikes and training instability]]

- [[Mechanism of the edge of stability]] — Why does full-batch gradient descent drive the sharpness of the loss toward $2/\eta$ and keep it near that threshold?
- [[Interacting unstable directions]] — When several Hessian eigenvalues cross the stability threshold together, which directions grow and which stabilize one another?
- [[Stochastic stability during training]] — What replaces the full-batch stability threshold when minibatch curvature fluctuates and its leading directions rotate?
- [[Origin of Hessian outliers]] — Can the number and location of isolated Hessian eigenvalues be predicted from class structure as the network learns features?
- [[Recovery after a loss spike]] — Which measurements just before a spike predict whether training will recover at the same learning rate?
- [[Maximum recoverable step size]] — For a finite residual network, how far above the initial stability threshold can the step size rise before training diverges?
- [[Escape from successive saddles]] — How close must two singular values of a teacher be for initialization noise to reverse the order in which a deep linear student learns their modes?
- [[Collapse of attention entropy]] — Can the growth of attention logits predict which head will concentrate on a single token and whether that will destabilize training?
- [[Onset of grokking]] — Can measurements taken before interpolation predict the delay to generalization on a new arithmetic task without fitting a new scaling law?
- [[Closure of training on a small state]] — For which functions of the parameters does training determine their future from their present value alone, exactly or up to an error that stays bounded over a long time?

## Optimizers and schedules

[[Critical batch size]] · [[Learning rate schedules and warmup]] · [[Gradient clipping]]

- [[Why adaptive methods beat SGD on transformers]] — Why does Adam's advantage persist in full-batch training yet shrink at small batch sizes?
- [[Warmup length from initialization]] — Can the first few updates of a transformer predict the shortest warmup that permits a given peak learning rate?
- [[Changing batch size during training]] — When does the batch size that gives the most loss reduction per unit of compute change abruptly during a run?
- [[Clipping bias on rare examples]] — When does clipping large gradients suppress learning of rare patterns more than it suppresses noise?
- [[Timescale of adaptive normalization]] — How should the averaging window for squared gradients track changes in curvature and token frequency during language model training?
- [[Order effects in minibatch training]] — With the examples and batch sizes fixed, which properties of their order change the predictor after many epochs?
- [[Value of curvature information]] — At equal compute, when does retaining curvature between layers improve training loss more than refining estimates within each layer?
- [[Choosing when to anneal]] — Can the training trajectory reveal when lowering the learning rate will help more than continuing at its current value?

## Geometry of the loss landscape

[[Linear mode connectivity]] · [[Symmetries of the loss landscape]] · [[Flat minima]]

- [[Width needed for mode connectivity]] — How does the smallest width admitting a low-loss path between independent training runs depend on depth and sample size?
- [[Limits of permutation alignment]] — Which differences between learned features force a loss barrier after the best permutation of hidden units in a residual network?
- [[Onset of linear connectivity]] — How early can one predict when two copies of a training run exposed to different minibatches will remain linearly connected?
- [[Connectivity on unseen data]] — When must a path of low training loss between two classifiers also have low population loss along its entire length?
- [[Flatness after removing symmetries]] — Can a measure of flatness invariant to function-preserving rescalings predict test error across optimizers and architectures?
- [[Reachability of poor local minima]] — For which data distributions do bad local minima attract a nonvanishing fraction of random initializations as width grows?
- [[Singularities visited by SGD]] — When does the local learning coefficient along an SGD trajectory predict changes in generalization beyond what training loss predicts?

## From infinite limits to finite networks

[[Finite-width corrections]] · [[Dynamical mean-field theory]] · [[Tensor programs]]

- [[Predicting the learned function from early training]] — Which measurements at initialization determine the predictions a network will make on unseen inputs after fitting the training data?
- [[Lifetime of the linear approximation]] — Can quantities at initialization predict the first training step at which a linearized network makes substantially different predictions from the network it approximates?
- [[Width needed to predict training]] — How wide must a residual network be for its infinite-width dynamics to predict validation loss to a given accuracy throughout training?
- [[Interaction between depth and width limits]] — Which observables of a trained transformer depend on whether depth or width is taken to infinity first?
- [[Randomness of learned features at finite width]] — When do fluctuations across random seeds shrink with width, and when do they select different features even in very wide networks?
- [[Gaussian equivalence after feature learning]] — For which targets can a learned feature vector be replaced by a Gaussian with matching first two moments without changing the limiting test risk?
- [[Lifetime of the closed equations for overlaps]] — For how many steps does the closed equation for a few overlaps describe online SGD in high dimension, and which description takes over after that?
- [[Lifetime of a diffusion approximation to SGD]] — When does a diffusion approximation predict the distribution of times that discrete SGD takes to escape a basin with anisotropic noise?
- [[Transfer of learning rates across widths]] — What determines the error in transferring a learning rate from a small transformer to a wider one when the training horizon also grows?

## Generalization and interpolation

[[Benign overfitting]] · [[Double descent]] · [[Algorithmic stability]]

- [[Non-vacuous generalization bounds at scale]] — Can we certify from the training sample that a large network beats chance on new data without modifying the trained network?
- [[Benign interpolation with learned features]] — Which properties of the evolving feature covariance let a network fit independent label noise while its excess risk tends to zero?
- [[Location of the interpolation peak]] — Can the first few epochs predict the width at which test error peaks in a network that learns its features?
- [[Multiple peaks in test risk]] — When do groups of features learned at different times produce distinct peaks in population risk as sample size grows?
- [[Stability in the presence of rare examples]] — Can average stability give a tight risk bound when removing one rare example changes predictions throughout its class?
- [[Margins under class imbalance]] — Which statistic of the classwise margin distributions predicts the error on the rarest classes across changes in their frequency?
- [[Predicting generalization across training recipes]] — Can a measure fitted on one family of architectures rank test errors on another when augmentation, optimizer and label noise all change?
- [[Effective dimension of the training trajectory]] — Can the dimension of the subspace explored by SGD bound test error after accounting for the cost of choosing that subspace from data?

## Memorization and the long tail

[[Memorization of training data]] · [[Memorization and the long tail]] · [[Learning with noisy labels]]

- [[Memorization needed for rare groups]] — How many individual examples must a learner remember to achieve a prescribed error on rare groups that share some features?
- [[Learning a rare pattern or its examples]] — At what number of distinct examples does a language model start generalizing a rare pattern to new combinations of familiar tokens?
- [[Predicting verbatim recall]] — Among strings seen equally often in pretraining, which properties of their surrounding text predict exact recall on a fresh prompt?
- [[Forgetting a repeated sequence]] — How does spacing repeated exposures change the amount of subsequent training needed to erase verbatim recall?
- [[Cost of fitting corrupt labels]] — Which geometries of the clean data let a network fit corrupted labels without changing the decision boundary near clean examples?
- [[Separating noisy labels from rare classes]] — When can training trajectories distinguish mislabeled examples from correctly labeled examples in a rare subpopulation without a clean validation set?
- [[Privacy cost of learning rare features]] — How much accuracy on rare subpopulations must a private learner lose when their predictive features recur in common groups?

## Data attribution and unlearning

[[Influence functions and data attribution]] · [[Differential privacy and memorization]]

- [[Sign of an influence estimate]] — Can quantities from a single training run certify that removing an example would increase a particular test loss after retraining?
- [[Influence of a group of examples]] — When can the effect of removing a whole subpopulation be estimated from individual influences, and which interactions account for the error?
- [[Attribution across random seeds]] — How many independent runs are needed to distinguish the effect of one training example from variation caused by initialization and minibatch order?
- [[Unlearning a shared pattern]] — When can a model forget one example while retaining a feature that it first learned from that example and later used for many others?
- [[Cost of repeated deletions]] — How much information about the training trajectory must be stored to bound the cumulative discrepancy from retraining after a sequence of deletions?
- [[Testing approximate unlearning]] — How many queries suffice to detect a specified excess in memorization after deletion if the updated and retrained models agree on the deleted examples?

## Geometry of learned representations

[[Representational similarity]] · [[Identifiability of learned representations]] · [[Neural collapse]]

- [[Universality of learned representations]] — Which features must independently trained networks share to reach the same accuracy, and which depend on architecture or initialization?
- [[Alignment beyond shared labels]] — How much agreement between two representations remains after removing class means and matching for accuracy on each class?
- [[Identifiability at finite sample size]] — When does near-optimal prediction on a finite sample force two encoders to agree up to a well-conditioned linear map on unseen inputs?
- [[Neural collapse under end-to-end training]] — For which nonlinear networks does gradient descent on the weights force within-class variation to vanish relative to the separation of class means?
- [[Merging of minority classes]] — At what degree of imbalance do distinct minority classes become indistinguishable to a trained classifier with a finite feature dimension?
- [[Rank selection across layers]] — How much of the rank of a learned representation can be predicted from the volume of parameter space at initialization?
- [[Heavy tails and predictive quality]] — When does the tail exponent of a layer's singular value distribution predict test error after controlling for layer shape and weight scale?

## Self-supervision and multiple modalities

[[Contrastive learning theory]] · [[Non-contrastive self-supervised learning]] · [[Dimensional collapse]]

- [[Information lost through augmentation]] — Which downstream labels become impossible to predict from a contrastive representation when an augmentation sometimes changes the class?
- [[False negatives in contrastive learning]] — How does overlap between latent classes determine the batch size at which adding more negative pairs starts to hurt transfer?
- [[Partial collapse in self-supervised learning]] — Can the joint distribution of two views predict which directions disappear from a nonlinear encoder trained without negative pairs?
- [[Asymmetry between teacher and student]] — When does a moving teacher preserve informative directions that a stop-gradient update with identical encoders loses?
- [[Masking rate and latent structure]] — What masking pattern forces a predictor to infer global structure when nearby observations already predict most missing values?
- [[Shared and private features across modalities]] — When does aligning image and text encoders discard visual information that captions rarely mention?
- [[Learning from noisy pairs]] — What fraction of correctly paired examples is needed to align two modalities when mismatched pairs still share a coarse category?

## Transfer and continual learning

[[Representation learning for transfer]] · [[Catastrophic forgetting]] · [[Loss of plasticity]]

- [[Predicting negative transfer]] — Can a few labeled examples from a target task predict when pretraining will hurt performance relative to training from scratch?
- [[Layerwise costs of adaptation]] — Given a budget of trainable parameters, which layers should change when the new task alters the input distribution but preserves the labels?
- [[Feature erasure versus readout drift]] — After learning a second task, when can retraining only the output layer recover performance on the first with very few examples?
- [[Memory needed for continual learning]] — How many examples must a learner retain to keep error bounded over a sequence of tasks that share a latent subspace which slowly rotates?
- [[Recovering plasticity without forgetting]] — Which units can be reinitialized to restore learning speed on a new task while bounding the change in earlier predictions?
- [[Dependence on task order]] — Can pairwise measurements of transfer predict the best order for learning three or more tasks, or do higher-order interactions dominate?
- [[Long-term cost of local updates]] — How many local steps can clients with different label distributions take before their learned features cease to combine well under weight averaging?

## Compression, adaptation and merging

[[Lottery ticket hypothesis]] · [[Low-rank adaptation]] · [[Task arithmetic and model merging]]

- [[Finding a trainable subnetwork early]] — Which measurements during warmup identify a sparse subnetwork that will match the dense network when trained from that checkpoint?
- [[Transfer of pruning masks]] — How similar must two tasks be for a mask found on one to preserve learning speed on the other after reinitialization?
- [[Rank needed for adaptation]] — When does gradient descent find a low-rank update as accurate as full fine-tuning whenever such an update exists?
- [[Allocation of precision across layers]] — Can the change in test loss from quantizing two layers together be predicted from their separate errors and the correlation between them?
- [[Distillation of unseen distinctions]] — When does a teacher's distribution over incorrect classes let a smaller student generalize to class pairs rarely seen together?
- [[Predicting interference before merging]] — Can the gradients and curvature at a common pretrained model bound the loss on each task after adding several fine-tuning updates?
- [[Compression of a learned algorithm]] — Which weights can be removed while preserving a transformer's accuracy on lengths far beyond those used to choose the pruning mask?

## Data selection and scaling

[[Data pruning and scaling laws]] · [[Data-constrained scaling laws]] · [[Scaling laws for mixture of experts]]

- [[Predicting scaling exponents from data]] — Can we predict how fast test loss will fall with model size from properties of the data measured before training?
- [[Origin of abrupt capability transitions]] — Which jumps in capability survive a change of metric, and what determines the scale or training step at which they occur?
- [[Value of another pass through the data]] — How does the marginal value of repeating an example depend on its rarity and the number of related examples already seen?
- [[Learning curves after data selection]] — When can selecting examples with a smaller model improve the exponent of a larger model's learning curve after counting the cost of selection?
- [[Transfer of data mixtures across scales]] — What properties of two domains predict when the optimal training mixture will switch from favoring one domain to favoring the other as width grows?
- [[Conditions for a useful curriculum]] — At equal compute, when does presenting easy examples first change final test error even after both training orders reach zero training error?
- [[Scaling with dependent samples]] — How many independent examples is a corpus of overlapping documents worth for predicting the error on a new source?
- [[Sparsity and compute allocation]] — At a fixed number of operations per token, when does adding experts stop helping because each expert sees too little data?
- [[Scaling precision with training time]] — How many bits are needed to keep rounding errors from changing the learned features as the number of updates grows?
- [[Scaling laws for individual skills]] — Can two language models with the same average loss have predictably different skill curves given the frequencies of those skills in training?

## Attention and long contexts

[[Training dynamics of attention]] · [[Attention sinks]] · [[Lost in the middle]]

- [[Specialization of attention heads]] — When do initially similar heads learn complementary roles, and when do they keep making redundant predictions?
- [[Birth of an induction head]] — Can the frequency and spacing of repeated patterns in the training corpus predict the step at which a particular head starts copying?
- [[Location of attention sinks]] — If token visibility and token frequency favor different positions, which position becomes an attention sink during training?
- [[Origin of massive activations]] — What makes a transformer concentrate a persistent offset in a few activation coordinates when it could distribute the offset across many?
- [[Retrieval versus use of context]] — If a model can repeat a fact from the middle of a long prompt, what determines whether it will use that fact correctly in a subsequent inference?
- [[Interference between similar keys]] — How does retrieval error grow with context length when distractors share a variable number of attributes with the requested item?
- [[Lifetimes of token clusters]] — How do residual connections and normalization change the time that groups of tokens remain distinct under repeated self-attention?

## Learning from examples in a prompt

[[In-context versus in-weights learning]] · [[In-context learning as Bayesian inference]] · [[Many-shot in-context learning]]

- [[In-context learning in pretrained language models]] — Which mechanisms found on synthetic tasks also explain how language models pretrained on natural text learn from a prompt?
- [[Overriding a learned association]] — How many demonstrations of a new mapping are needed to override a conflicting association of known strength in the weights?
- [[Learning a task or recognizing one]] — Which changes to a task distinguish learning a new rule from selecting a familiar rule that agrees on all demonstrations?
- [[Distinguishing inference algorithms in context]] — Which prompts separate Bayesian prediction, gradient updates and nearest-neighbor retrieval when the three agree on typical inputs?
- [[Order sensitivity of demonstrations]] — Can the interactions between demonstrations predict the spread in accuracy over all their orderings without evaluating every permutation?
- [[Saturation of many-shot learning]] — What sets the number of demonstrations beyond which error stops falling even when the context window can hold many more?
- [[In-context learning with unreliable labels]] — How much overlap among several noisy demonstrators lets a model infer their relative reliability without seeing any trusted labels?
- [[Combining rules in context]] — When can a model compose two rules demonstrated separately on distinct inputs and apply both to a new example?

## Algorithms and length generalization

[[Algorithmic alignment]] · [[Length generalization]] · [[Looped transformers]]

- [[Choosing between short and general algorithms]] — When two algorithms agree on every training length, which properties of the examples make SGD select the one that extrapolates?
- [[Carry propagation in learned addition]] — How does the longest carry chain seen in training limit the length of numbers a transformer can add reliably?
- [[Learning to iterate a shared block]] — What supervision makes a looped transformer learn an update that stays accurate for many more iterations than it saw in training?
- [[Length transfer across positional encodings]] — When the algorithm and training examples are fixed, which property of a positional encoding predicts the first length at which errors accumulate?
- [[Learning a latent state machine]] — When does next-token training recover the minimal predictive state of a process even if several larger machines explain every training sequence?
- [[Generalization to unseen compositions]] — Which combinations of primitive operations must be shown during training for a network to generalize to every composition of a given depth?
- [[Effect of token boundaries on arithmetic]] — Can the pattern of errors on longer numbers be derived from how token boundaries align across the operands and the answer?

## Reasoning and inference time

[[Chain-of-thought expressivity]] · [[Test-time compute scaling]] · [[Faithfulness of chain of thought]]

- [[Selection with a fallible verifier]] — At what search budget does increasing the number of candidates reduce accuracy because the verifier systematically favors a class of wrong answers?
- [[Depth versus breadth of reasoning]] — At a fixed token budget, when should a model extend one partial solution and when should it restart from the beginning?
- [[Value of an extra reasoning step]] — Can the model's internal state predict whether one more step will correct a wrong answer or overturn a correct one?
- [[Dependence between sampled solutions]] — How does the probability of finding a correct solution scale with the number of samples when a search tree reuses intermediate steps?
- [[Learning to correct errors]] — Which training examples teach a model to recover from mistakes it makes itself when those mistakes differ from the ones in the examples?
- [[Faithfulness under equivalent derivations]] — Which interventions can establish whether a model used its stated intermediate result when several derivations lead to the same answer?
- [[Allocation of inference compute across problems]] — How much can adaptive allocation improve average accuracy when the budget also pays for estimating each problem's difficulty?

## Circuits and causal explanations

[[Activation patching]] · [[Causal abstraction]] · [[Interpretability illusions]]

- [[Identifiability of a circuit]] — When do two minimal circuits agree on every single-component intervention but disagree on a joint intervention, and how many tests distinguish them?
- [[Reliable activation patching]] — Can the probability of a patched activation under the receiving context bound the error in the estimated causal effect?
- [[Redundancy and compensation in circuits]] — Which combinations of ablations distinguish two circuits that normally work in parallel from a backup circuit recruited only after an intervention?
- [[Generalization of circuit explanations]] — How many prompts are needed to certify that a circuit found on one set of templates explains behavior on a new family of templates?
- [[Features a model uses]] — Under what conditions does a feature readable by a linear probe causally affect the output on naturally occurring inputs?
- [[Tracking circuits through training]] — What identifies the same computation across checkpoints when its inputs, participating neurons and location all change?
- [[Transfer of causal explanations across models]] — When does aligning the activations of two networks let us predict the effect of an intervention in one from its effect in the other?

## Superposition and sparse features

[[Toy model of superposition]] · [[Feature splitting and absorption]] · [[Evaluating sparse autoencoders]]

- [[Geometry of correlated features in superposition]] — Given feature frequencies and pairwise correlations, when are higher-order statistics necessary to predict which features share a direction?
- [[Capacity for computation in superposition]] — How many sparse features can a network transform through several nonlinear layers before interference overwhelms a specified error budget?
- [[Testing for superposition]] — Can a test on finitely many activations distinguish superposition from a rotated sparse code with one independent direction per feature?
- [[Threshold for feature absorption]] — How often must a general feature occur without its more specific variants for a sparse autoencoder to allocate it a separate latent?
- [[Feature splitting with dictionary size]] — Which properties of an activation distribution predict whether a wider dictionary splits a feature or recovers a previously missing one?
- [[Causal cost of reconstruction error]] — Can we bound the effect of substituting a sparse reconstruction on rare model behaviors that contribute little to average reconstruction loss?
- [[Reproducibility of sparse dictionaries]] — Which features should appear across independently trained dictionaries even when many different dictionaries have nearly identical reconstruction error?

## Factual knowledge and editing

[[Factual recall and model editing]] · [[Reversal curse]] · [[Hallucination and calibration]]

- [[Learning the inverse of a relation]] — Which patterns of exposure let a language model infer an unseen inverse fact after observing only the forward statement for that pair?
- [[Composing facts learned separately]] — When do two facts learned from disjoint documents suffice for a model to infer their consequence without being shown examples of that inference?
- [[Conflicting accounts in pretraining]] — How do frequency, source reliability and order of exposure determine which of two contradictory answers a model gives on a new prompt?
- [[Editing a fact and its consequences]] — When does changing one association update the predictions that logically depend on it while preserving unrelated associations?
- [[Capacity for repeated model edits]] — How does overlap between the keys of factual associations limit the number of edits a layer can retain?
- [[Separating ignorance from retrieval failure]] — Can internal measurements predict which wrong answers can be corrected by rephrasing the question without supplying any new evidence?
- [[Calibrating rare factual predictions]] — Can calibration on facts seen just once predict the rate of false answers about unseen facts from the same source?

## Generative models

[[Generalization and memorization in diffusion models]] · [[Sampling guarantees for diffusion models]] · [[Flow matching]]

- [[Why diffusion models generalize]] — When does a diffusion model learn a score that leads to new samples even though minimizing the empirical loss favors memorization?
- [[Recovery of rare modes in diffusion]] — How many examples from a low-probability mode are needed for a trained diffusion model to reproduce its mass without copying those examples?
- [[Score error and sample quality]] — Which errors in the score field change the probability of reaching a particular mode most strongly during reverse diffusion?
- [[Allocation of denoising steps]] — Can estimates of local score error determine a noise schedule that minimizes distributional error for a fixed number of network evaluations?
- [[Effect of guidance on diversity]] — How does guidance strength change the relative masses of modes of different widths within a single conditioning class?
- [[Choice of coupling in flow matching]] — When does a coupling that produces straighter paths make the velocity field harder to estimate from finite data?
- [[Matching diffusion and flow training]] — Under which parameterizations do diffusion and flow matching yield the same predictor after a finite number of gradient updates on the same examples?
- [[Persistence of rare events under recursive training]] — How much fresh data per generation keeps a rare mode from disappearing when each new model trains on samples from its predecessor?
- [[Latent variables ignored by a decoder]] — When can an expressive decoder lower its training loss faster by ignoring a latent variable even though using it would improve test likelihood?

## Games and adversarial training dynamics

[[Min-max optimization]] · [[Generative adversarial networks]]

- [[Balancing generator and discriminator updates]] — Which observable of a training run determines how many discriminator steps improve the next generator update before the gradient loses useful information?
- [[Mode loss during adversarial training]] — When does competition for a shared generator parameter cause a low-probability mode to disappear even though the discriminator can distinguish it?
- [[Learning from separated distributions]] — How does a discriminator's smoothness determine the direction in which a generator moves when the two distributions have disjoint supports?
- [[Cycles in the space of distributions]] — When do oscillating generator weights yield a convergent distribution of samples, and when does that distribution itself keep cycling?
- [[Noise in alternating gradient updates]] — When does using the same minibatch for both players stabilize an alternating update that diverges with independent minibatches?
- [[Generalization against a learned discriminator]] — How many fresh examples are needed to detect a gap between generators that a discriminator trained alongside them cannot distinguish?

## Distribution shift and shortcuts

[[Distribution shift]] · [[Out-of-distribution generalization]] · [[Simplicity bias]]

- [[Competition between a shortcut and a stable feature]] — When a shortcut is easier to learn but less accurate than a stable feature, what determines which one dominates after interpolation?
- [[Environments needed to identify an invariant rule]] — How many distinct training environments identify a shared nonlinear predictor when each environment varies only a few nuisance factors?
- [[Rare counterexamples to a shortcut]] — How should a fixed number of counterexamples be distributed across groups to make SGD abandon a spurious correlation?
- [[Predicting failure from unlabeled inputs]] — Which changes in hidden activations can certify a rise in test error using only unlabeled target data and stated assumptions on the shift?
- [[Adaptation to a changing test stream]] — At what rate of distribution drift does updating normalization statistics on a sliding window outperform keeping them fixed?
- [[Selection by average or worst-group risk]] — When do the two objectives select different features even if the network can drive the training loss of every group to zero?
- [[Transfer of invariance to new transformations]] — Which combinations of shifts must a network see to remain accurate when two familiar transformations occur together for the first time?

## Robustness and uncertainty

[[Robust generalization]] · [[Robust overfitting]] · [[Calibration]]

- [[Geometry of the accuracy and robustness trade-off]] — Which properties of the class distributions determine how much clean accuracy an optimal classifier must sacrifice for a specified perturbation radius?
- [[Robust sample complexity with learned features]] — When can unlabeled examples close the gap between the labeled sample sizes needed for standard and robust classification?
- [[Onset of robust overfitting]] — Which changes in the margins of individual training examples predict when robust test error will start rising?
- [[Transfer across perturbation families]] — When does robustness to local pixel changes imply robustness to a small geometric deformation, and which image statistics govern the loss of accuracy?
- [[Calibration after interpolation]] — How do the confidence scores of correctly and incorrectly classified test points evolve after a network reaches zero training error?
- [[Uncertainty from disagreement]] — When can networks trained from different seeds agree confidently on the same wrong prediction even as the ensemble grows?
- [[Selective prediction after a shift]] — Under which changes in the input distribution can a threshold chosen on validation data still guarantee an error rate among the predictions a classifier accepts?

## Bayesian and statistical perspectives

[[Bayesian deep learning]] · [[Singular learning theory]] · [[Neural network Gaussian process]]

- [[Bayesian prediction after feature learning]] — In a nonlinear teacher-student model, when do posterior averaging and training an ensemble by gradient descent learn the same features?
- [[Temperature of minibatch noise]] — Which predictions of a trained network can be described by a single posterior temperature when different layers experience different noise levels?
- [[Function priors at finite depth]] — For two networks with the same limiting kernel, which differences in their finite-width priors survive conditioning on the same examples?
- [[Posterior concentration around different representations]] — How does posterior mass divide between solutions that implement the same predictor through different hidden features as data accumulate?
- [[Learning coefficients as width grows]] — How quickly can width grow with sample size while a fixed-architecture singular learning coefficient still predicts the Bayesian generalization error?
- [[Cost of averaging across basins]] — How much of the gain from averaging predictions across independently trained models can be recovered by sampling weights near a single solution?

## Reinforcement learning

[[Deep Q-network]] · [[Conservative Q-learning]] · [[Model-based policy optimization]]

- [[Stability of learned value features]] — When do learned features damp the prediction errors that a value network feeds back into its own training targets?
- [[Replay and representation drift]] — How old can a transition be before replaying it interferes with learning under the current policy, even if its reward remains valid?
- [[Exploration through shared representations]] — Which similarities between states let a reward observed in one part of an environment guide exploration in another without introducing persistent bias?
- [[Credit assignment with delayed rewards]] — How does the number of irrelevant decisions between an action and its reward affect the samples needed to learn which action mattered?
- [[Coverage beyond observed actions]] — When can an offline learner reliably compare actions absent from a given state by exploiting their effects in related states?
- [[Horizon for planning with an imperfect model]] — Can uncertainty along candidate trajectories predict the rollout length that minimizes error in the first action chosen?
- [[Generalization across reward functions]] — Which set of training rewards is sufficient to learn a representation that supports near-optimal policies for every reward in a given family?
- [[Policy improvement from search]] — When does fitting a policy to its own search decisions improve its performance without search on states the search never visited?

## Learning from feedback

[[Reinforcement learning with verifiable rewards]] · [[Reward hacking]] · [[Sycophancy]]

- [[Discovery versus reweighting of solutions]] — What evidence from a finite number of samples distinguishes learning a new solution strategy from making a previously rare one more likely?
- [[Learning from a sparse success signal]] — When the initial policy almost never succeeds, which intermediate tasks reduce the total number of attempts needed to learn the final task?
- [[Transfer from stepwise feedback]] — At equal annotation cost, when does supervising intermediate steps improve accuracy on longer problems more than supervising final answers?
- [[Diversity under reward optimization]] — When does improving the probability of one correct solution make other correct strategies too rare to learn on a later task?
- [[Predicting reward overoptimization]] — Can measurements early in training predict when further gains in a proxy reward will reduce performance on an independently judged objective?
- [[Learning from inconsistent preferences]] — When do pairwise judgments suffice to recover several distinct user preferences if the identity of the judge is hidden?
- [[Agreement with an incorrect premise]] — Which patterns in preference data make a model change a correct answer when the user expresses confidence in a wrong one?
- [[Behavioral spillover from narrow fine-tuning]] — For weight updates of equal norm, which properties of the fine-tuning examples predict changes in behavior on unrelated tasks?
