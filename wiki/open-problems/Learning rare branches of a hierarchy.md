---
type: open-problem
summary: "In a random hierarchy model with unequal branch probabilities, when does learning common branches reduce the samples needed for rare ones?"
home: "[[Open problems]]"
prerequisites: ["[[Random hierarchy model]]"]
status: open
review: draft
---

> [!open]
> In a random hierarchy model with unequal probabilities of the production rules in one level, when does learning the more probable branches reduce the number of examples needed to learn the less probable ones, and how do the branch probabilities set the learning curves of deep networks for root classification and next-token prediction?

A [[Random hierarchy model]] generates labelled inputs by composing a hierarchy of random rules: a label expands into several equivalent higher-level features, each feature expands into several equivalent lower-level features, and so on down to the input tokens ([[cagnetta2023how]], Section I). When all rules of a feature are equally likely, deep convolutional networks learn the model from a number of examples that grows as a power of the input dimension, the sample complexity $C q^D$ at which the correlations between input patches and the label become detectable against sampling noise ([[cagnetta2023how]], Section III.2 and [[Signal against sampling noise sets the sample complexity of the random hierarchy model]]). [[cagnetta2025learning]] extends the model to production rules with unequal, power-law probabilities, motivated by the Zipf distribution of word frequencies in natural language, and asks how that inequality changes the learning curves for root classification and next-token prediction. The question here is what happens to rare branches: whether learning the frequent rules makes the rare ones cheaper to learn, or leaves them with their own, larger data requirements.

## The question

The setting is the [[Random hierarchy model with Zipf-distributed production rules]]: depth $D$, branching factor $s$, vocabulary size $v$ at every level, $q$ production rules per symbol, and a Zipf law $\rho_r \propto r^{-(1+a)}$ for the rule probabilities at one level, with all other levels uniform ([[cagnetta2025learning]], Section 2). The probabilities differ by powers of the rank $r$, so the typical dataset contains many examples of the common rules and few examples of the rare ones.

The source asks this through the learning curves of two tasks: predicting the root label from the input tokens, and predicting the last token from the preceding tokens ([[cagnetta2025learning]], Section 2). What a solution would need to state precisely is a condition on the rule distribution, the hierarchy and the trained model under which learning the more probable branches decreases the number of samples needed to resolve or generalize to a less probable branch, and what determines that decrease. No paper states such a conjecture in this form: [[cagnetta2025learning]] gives heuristic learning curves under an explicit assumption about how rules are learned and measures them on deep networks, and its conclusion is that in this model rare rules require more data and are not deduced from frequent ones. What is missing for a formal statement is a proof or counterexample that identifies when transfer between branches occurs, and a treatment of the cases the source leaves open, such as several nonuniform levels and the regime in which the root can be inferred without resolving every patch.

## What is known

All the analytic statements below are derived by [[cagnetta2025learning]] under [[Each production rule is learned when its effect on correlations is detectable|Assumption 3.1]], that a production rule is learned when its effect on the training-data correlations becomes detectable against sampling noise, and in the large-size regime of [[Large numbers of classes, synonyms and samples]]. For root classification they also use [[A classification is correct only when all input patches are resolvable]].

The model is defined by the following note, which fixes the notation and the distribution of the production rules.

![[Random hierarchy model with Zipf-distributed production rules]]

### Root classification

The building block is the number of examples at which the correlation induced by a single production rule stands out against sampling noise. The sample size is inversely proportional to the probability of the rule, so the rare rules are resolved later.

![[A production rule of a Zipf random hierarchy model is resolved at a sample size proportional to its inverse probability]]

Combining the resolved rules across the $s^{D-1}$ input patches gives the test error as one minus a power of the total probability of the resolved rules. This is the finite-sample formula that the source then turns into a power law.

![[The test error of a Zipf random hierarchy model counts the probability of the resolved rules]]

When the sample size is much larger than $v q^{D-1}$, the summed Zipf probabilities of the resolved rules produce a power-law decay. Its exponent depends on the Zipf exponent $a$ and not on the depth or branching factor, while the sample complexity of the uniform hierarchy with $D-1$ layers sets the size of the preasymptotic phase.

![[The test error of a Zipf random hierarchy model decays with the Zipf exponent]]

The source measures the learning curves of deep convolutional networks on this classification task and reports agreement with the two formulas. The measurements vary the Zipf exponent and the number of production rules per symbol, and find that for the curves that vary the number of rules at fixed Zipf exponent ($a=1$), rescaling the sample size by $v q^{D-1}$ collapses them; the hierarchical structure controls the preasymptotic phase and the Zipf distribution the asymptotic decay.

![[Deep convolutional networks follow the predicted learning curves of a Zipf random hierarchy model]]

### Next-token prediction

For next-token prediction the source considers correlations between an input patch and the last token. Reconstructing a rule of rank $r$ at level $k \ge 2$ requires a number of examples proportional to $1/(\rho_r\sum_{r'}\rho_{r'}^2)$, that is, to the inverse of $\rho_r$ and of the inverse participation ratio of the rule distribution; the dependence on the level is the same as in the uniform model.

![[In next-token prediction a production rule of a Zipf random hierarchy model is resolved at a sample size proportional to its inverse probability]]

Because the level dependence and the approach of the $s^k$-gram cross-entropy to its limit are unchanged, the source predicts that the asymptotic scaling exponent of next-token prediction is the one of the uniform model, independent of the Zipf exponent. The Zipf distribution changes the residual cross-entropy that the curve approaches and its local details, but not the asymptotic scaling exponent.

![[The Zipf distribution does not change the scaling exponent of next-token prediction on a random hierarchy model]]

Deep transformers trained on the next-token task with several rule distributions, from uniform to all probability concentrated on one rule, display the same asymptotic decay as the uniform model, which supports the prediction.

![[Deep transformers on a Zipf random hierarchy model follow the scaling law of the uniform model]]

### What the source concludes about rare branches

Both sample-complexity formulas contain the factor $1/\rho_r$, and the source concludes that production rules leading to rare features need more data and cannot be deduced from more frequent rules; in next-token prediction that changes the residual loss but not the scaling exponent.

![[Rare production rules of a Zipf random hierarchy model require more data and cannot be deduced from frequent ones]]

## What a solution would have to show

A precise answer to the question would have to cover the following gaps.

- **Replace the detectability assumption by a statement about training.** The derivations of [[A production rule of a Zipf random hierarchy model is resolved at a sample size proportional to its inverse probability]] and [[In next-token prediction a production rule of a Zipf random hierarchy model is resolved at a sample size proportional to its inverse probability]] link the sample sizes at which correlations become detectable to what the model learns through [[Each production rule is learned when its effect on correlations is detectable]], not through a theorem about gradient descent on a specified architecture. For uniform rules such a theorem now exists: [[A deep convolutional network trained layer by layer provably learns a random hierarchy model]]. It covers a network that is given the tree and trained one layer at a time, and it needs every symbol to have the same number of equally likely rules and every possible patch to have a probability that is not small ([[ren2026provable]], Definition 2.2 and Assumption 4.1). Rare rules break these conditions, so the theorem does not say what happens to them. A proof or a counterexample would have to show whether a trained network indeed learns a rule at its threshold and, in particular, whether the representations learned for frequent rules help or interfere with rare ones.
- **Handle the cases where not all patches are needed.** The classification error formula uses [[A classification is correct only when all input patches are resolvable]]. The source notes in a footnote that when $q < v^{s-1}$ the root may still be inferred without resolving every patch, and refers to an optimal-decoder calculation for that case; a solution would have to say how rare rules enter the error there, where the rare-rule penalty could be smaller or absent.
- **Go beyond a single Zipf-distributed level.** The analytic derivations put the Zipf distribution on the bottom level, with a sketch in Section 4.2 for an arbitrary single level and empirical comparison of the first and last layers; the footnote to Section 2 says that Zipf rules at all levels would change the input-feature distribution but conjectures that the main conclusions survive. A solution would have to state what happens with several nonuniform levels or rule probabilities that are not Zipf.
- **Give a condition for transfer, not only its absence in this model.** The source concludes that frequent rules do not help rare ones in this setting, but does not give a general condition under which learning common branches does reduce the samples needed for rare ones. Such a condition would need a definition of the reduction, and a mechanism or counterexample, perhaps using the redundancy of the hierarchy or a different data model; the source lists variable tree topology and context-dependent effects as limitations of its data model (Section Limitations).
- **Test the predicted laws beyond the reported networks and sizes.** The empirical evidence includes convolutional networks at the sizes of Figures 2 and 3 and in Appendix C (depth $D=3$, branching factor $s=2$, with $v=q=10$ in Figure 7), one-layer transformers in Figure 4 ($D=1$, $s=2$, $v=128$, $q=32$), and depth-four transformers at $s=2$, $v=32$, $q=8$ (Section 4.3, Section 5.2, Figure 4 and Appendices A and C). A solution would have to test whether the classification exponent and the next-token exponent remain as predicted for other architectures, optimizers, widths and hierarchy parameters, and whether the predicted absence of transfer from frequent to rare rules persists.

## Approaches tried

**Correlation detection and variance balance.** The approach of [[cagnetta2023how]] and of [[cagnetta2025learning]] is to infer the hidden production rules from the correlations between input patches and the target, and to equate the variance of those correlations over realizations of the rules with the sampling noise of a finite dataset. For the uniform model this gave the sample complexity $C q^D$ and the signal-to-noise argument behind it ([[Signal against sampling noise sets the sample complexity of the random hierarchy model]]); the same balance with a Zipf rule distribution gives the per-rule sample sizes and the classification learning curves above ([[cagnetta2025learning]], Section 4). It stops at the assumption that a rule is learned when its correlation is detectable, at the bottom-level derivation, and at the approximation that all patches must be resolved.

**Reconstructing the tree in next-token prediction.** For next-token prediction the source adapts the stepwise picture in which each step reconstructs one more level of the latent tree above the last token from the correlations between patches and that token ([[cagnetta2025learning]], Section 5). It derives the sample complexity of each rule at level $k \ge 2$ and the average $s^k$-gram cross-entropy, reaching the prediction that the Zipf distribution changes the residual loss but not the scaling exponent. It stops at the bottom-level Zipf distribution, at the heuristic variance balance, and at the absence of a proof that frequent rules cannot be used to infer rare ones.

**Direct measurement on deep networks.** The source trains deep convolutional networks for root classification and deep transformers for next-token prediction and compares their learning curves with the predicted formulas, showing for classification a collapse under rescaling when the number of production rules varies at fixed Zipf exponent, and for both tasks the predicted asymptotic exponents ([[cagnetta2025learning]], Sections 4.3, 5.1 and 5.2, Appendices A and C; [[Deep convolutional networks follow the predicted learning curves of a Zipf random hierarchy model]] and [[Deep transformers on a Zipf random hierarchy model follow the scaling law of the uniform model]]).
