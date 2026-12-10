---
type: concept
summary: What differential privacy costs in accuracy, and why on long-tailed data near-optimal accuracy requires memorizing the labels of rare examples.
home: "[[Generalization]]"
prerequisites: ["[[Population risk]]", "[[Empirical risk minimization]]"]
status: partial
review: draft
---

> [!claim]
> Differential privacy limits how much one training example can change the output of a learning algorithm; on data drawn from a long-tailed mixture of subpopulations, reaching near-optimal accuracy requires memorizing the labels of rare examples, so the guarantee has an accuracy cost that falls on the tail.

**Differential privacy** is a guarantee on a randomized algorithm: adding or removing one training example changes the probability of any output by at most a factor $\mathrm{e}^{\varepsilon}$ and an additive term $\delta$ ([[abadi2016deep]]). **Memorization**, in the sense of this page, is what an algorithm does when it predicts the label of an example much better with the example in the training set than without it ([[feldman2020does]]). Privacy is a constraint on what a released model may reveal; memorization is a description of what training does. On long-tailed data the two meet: the labels of rare examples are the ones that must be memorized, and they are the ones that the privacy guarantee limits. [[feldman2020does]] turns this into a theorem that bounds the accuracy cost of differential privacy on such data, and [[abadi2016deep]] measures the cost for deep networks on MNIST and CIFAR-10.

## Intuition

The definition of differential privacy compares two runs of the same algorithm on samples that differ in one example. Every output must have almost the same probability in the two runs, so no single example can move the model much. For a learning algorithm this is a bound on memorization: if the label of an example is unpredictable from the rest of the sample, then an algorithm that fits it must rely on the example itself, and the definition says how much it may rely on it. [[feldman2020does]] makes this precise in Section 4.3.

Rare examples are where this bites. In a long-tailed distribution most of the mass sits in a few common subpopulations, but a sample of $n$ examples still contains many subpopulations that appear exactly once. [[feldman2020does]] argues that fitting the label of such a singleton is what lets the algorithm predict the subpopulation, and the subpopulation is worth its frequency, of order $1/n$, in the expected error. The total weight of the subpopulations at that frequency is not negligible, so an algorithm that refuses to fit the singletons gives up a fixed amount of accuracy, not an amount that vanishes as the sample grows.

The lower bounds hold for every algorithm that satisfies the privacy definition, however it is implemented; they are not about the noise that a particular procedure adds. That is why they say something about private training in general rather than about one procedure.

> [!example] The size of the effect in the paper's model
> For a Zipf frequency prior over $N = 50{,}000$ subpopulations and $n = 50{,}000$ samples, [[feldman2020does]] computes that not fitting an example costs at least about $0.47/n$ in expected error, against a worst-case loss per point of about $0.09/n$. About $17\%$ of the sample are singleton examples, so an algorithm that does not fit them is suboptimal by about $7\%$ (Section 1.1).

## The smallest model that shows it

Take a finite domain of $N$ points and let each point be a subpopulation, as in the model of [[feldman2020does]]: the frequency of each point is drawn from a long-tailed prior and normalized, the labels are drawn from a prior over functions, and the learner sees $n$ examples. Nothing about the inputs matters; the question is only which labels the learner fits.

The optimal algorithm fits every example it sees and predicts the most likely label elsewhere. The cost of an algorithm that does not fit an example is its expected frequency given that it was observed. For a singleton that frequency is $\tau_1$, and the theorem [[Not fitting the training set costs excess error on long-tailed data]] says that the excess error is at least $\tau_1$ times the expected number of singletons that the algorithm misclassifies. For a long-tailed prior with a non-negligible weight at frequencies of order $1/n$, $\tau_1$ is of order $1/n$, and the number of singletons is a constant fraction of $n$, so the product is a constant: the algorithm is suboptimal by an amount that does not fall with the sample size.

Now add the privacy guarantee. A differentially label-private algorithm cannot raise the probability of the correct label on a singleton by more than $\mathrm{e}^{\varepsilon} - 1 + \delta$ over what it would predict without the example. Averaged over a uniform prior on the label, it predicts the observed label with probability at most $\mathrm{e}^{\varepsilon}/|\mathcal{Y}| + \delta$, so it misclassifies the singleton with probability at least $1 - \mathrm{e}^{\varepsilon}/|\mathcal{Y}| - \delta$ on average. The result [[Differential privacy costs excess error on long-tailed data]] puts this together with the weight of the singleton and the confidence margin of its label. For small $\varepsilon$ and a long-tailed prior the excess error is a constant; the guarantee has converted the accuracy that memorization would have bought into a lower bound on the error.

This is the model in which the theorem is proved. It has no network, no continuous data and no optimization. What it does not show is how large the effect is for a particular network on a particular dataset; that is what the experiments in the next section measure.

## Formal statement

The guarantee is the standard one of the private training literature. [[abadi2016deep]] states it for a randomized mechanism on adjacent datasets, and the wiki records it as the condition that a private algorithm satisfies.

![[Differential privacy (definition)]]

The first quantitative cost is for convex empirical risk minimization. It does not need a long tail: for a Lipschitz convex loss, privacy alone can force an excess empirical risk that grows with the dimension, up to the sample size, and falls only with the privacy parameter.

![[Differentially private convex empirical risk minimization pays an excess risk of order root p over epsilon]]

The second ingredient is the notion of memorization that the argument uses. It is per example and per sample: the amount by which seeing the example raises the probability that the algorithm predicts its label.

![[Label memorization (definition)]]

With the definition in hand, the cost of not fitting the training set is a theorem about the frequency prior alone. It holds for every frequency prior, every learning algorithm and every labelling prior.

![[Not fitting the training set costs excess error on long-tailed data]]

The privacy guarantee enters through a weaker notion than differential privacy: it protects only the label of one example, and only through the prediction at one input. [[feldman2020does]] proves the cost for this notion, which differential privacy implies.

![[Differential label privacy (definition)]]

Combining the two gives the accuracy cost of privacy; on long-tailed data the weight of the singletons makes it a constant. The bound is the weight of the singleton examples times their label uncertainty minus the privacy terms.

![[Differential privacy costs excess error on long-tailed data]]

The private training procedure that the experiments use is the differentially private version of stochastic gradient descent: clip each per-example gradient, add Gaussian noise to the average, and account for the privacy cost of the steps.

![[Differentially private SGD (definition)]]

On MNIST and CIFAR-10 this procedure reaches lower test accuracy than non-private training, and the accuracy rises as the privacy parameter grows.

![[Differentially private SGD lowers test accuracy as the privacy budget tightens]]

## Evidence and limits

The empirical evidence on this page is the MNIST and CIFAR-10 experiment of [[abadi2016deep]]. On MNIST the private model reaches $97\%$ test accuracy at $\varepsilon = 8$ against $98.30\%$ without privacy, and falls to $90\%$ at $\varepsilon = 0.5$. On CIFAR-10 it reaches $73\%$ at $\varepsilon = 8$ against about $80\%$ without privacy. The paper reports that the drop is about $1.3$ points on MNIST at $\varepsilon = 8$ and about $7$ points on CIFAR-10.

The paper also measures the gap between training and test accuracy. On MNIST the private model's two accuracies are close, while the gap of the non-private model grows with the number of epochs.

![[Differentially private training has a small training-test gap]]

The limits are as important as the numbers. The convex lower bound of [[bassily2014private]] is for the excess empirical risk on a worst-case dataset and for losses that are convex and Lipschitz; it does not apply to a deep network's non-convex training objective, and it does not bound the generalization error. The long-tail bound of [[feldman2020does]] is for an unstructured finite domain or for a mixture model under a coupling condition; the paper says the continuous case needs that condition, which it shows for linear predictors and expects for nearest-neighbour rules and for deep networks. Its privacy notion is weaker than differential privacy, and its conclusion is a lower bound on the expected error, not a statement about every run.

The claim is also conditional in ways the opening names. If the frequency prior has no weight at frequencies of order $1/n$, the weight $\tau_1$ is negligible and the long-tail argument gives nothing; on balanced data privacy need not cost accuracy through this route. If the loss is strongly convex, [[bassily2014private]] gives a private algorithm whose excess empirical risk is of order the dimension divided by the strong-convexity parameter, the sample size and the square of the privacy parameter, and a matching lower bound when the strong-convexity parameter is bounded below; this falls with $n$ rather than staying constant. If $\varepsilon$ is large enough that $\mathrm{e}^{\varepsilon} \lVert \mathcal{P}(x_i \mid S^{\setminus i}) \rVert_\infty \ge 1$, the bound of [[Differential privacy costs excess error on long-tailed data]] is vacuous. And the CIFAR-10 experiment trains its convolutional layers on the public CIFAR-100 dataset, so the softmax layer and either the top or both fully connected layers are private.

## Relation to other ideas

Differential privacy is a stability condition: two samples that differ in one example lead to output distributions that are close. [[feldman2020does]] notes in Section 4.3 that this is related to uniform stability, the property that gives the generalization bounds of [[Algorithmic stability]]; [[Uniform stability bounds the expected generalization gap]] is the theorem that turns it into a bound. The label memorization value of [[Label memorization (definition)]] is the leave-one-out quantity that the stability of an algorithm controls: [[feldman2020does]] shows that its average equals the expected generalization gap, up to a term of order $1/n$. The private model of [[abadi2016deep]] has a small gap, which the paper says is consistent with the generalization properties of differential privacy.

The long tail itself is the subject of [[Memorization and the long tail]], which collects the evidence that memorizing rare examples is necessary for the best generalization. [[Memorization of random labels]] is a different phenomenon: it shows that a network can fit an arbitrary labelling, which is a statement about capacity, not about which labels a trained network actually uses. The measurement of which examples a trained network relies on is the subject of [[Influence functions and data attribution]].

For private training, the guarantee composes across the steps of the procedure, and the privacy parameter grows with the number of steps; the moments accountant of [[abadi2016deep]] is the tool that keeps that growth small enough to train a network. The clipping step of [[Differentially private SGD (definition)]] is the same operation as [[Gradient clipping (definition)]], applied per example to bound the influence of one example on the average. The question of how much of the accuracy gap of private training is inherent to the data and how much can be closed by better algorithms is left open by both papers: [[feldman2020does]] says its results imply that some of the gap is due to the long tail, and [[abadi2016deep]] says that closing the rest is a test for future research.
