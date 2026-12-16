---
type: open-problem
summary: "What fraction of correctly paired examples is needed to align two modalities when mismatched pairs still share a coarse category?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When a fraction $\nu$ of the training pairs of two modalities are mismatched — the two records come from different units but from the same coarse category — no source states the fraction of correctly paired examples at or below which training a joint embedding of the two modalities fails, or above which it succeeds. The sources in hand each hold on one side of the question and in a setting narrower than the one it is asked for: [[mazumder2022linear]] recovers the permutation and the coefficients of a linear regression in which $r$ of the pairs are moved by an unknown permutation, under a separation of the responses of mismatched records that the wiki reads as broken by structured category noise; [[slawski2019pseudo]] estimates the mismatch fraction and the coefficients of a shuffled regression by a mixture pseudo-likelihood and reports that practice breaks down around a mismatch fraction of $0.7$; [[yaras2026explaining]] proves that in contrastive training with parallel embeddings and a large inverse temperature the modality gap only closes as slowly as one over the log squared, and that at random initialization mismatched pairs make it larger; [[jia2021scaling]] measures that training on noisy image–text pairs still reaches strong representations at scale. None states the threshold as a function of what the mismatched pairs still share.

> [!notation]
> - $\nu$ — the fraction of training pairs that are mismatched: the two records of a pair come from different units.
> - $r$ — the number of mismatched pairs: the count of records whose response is moved by the unknown permutation.
> - $\Delta$ — the modality gap: the distance between the centers of the two modalities in the shared embedding space.
> - $\alpha_\star$ — the fraction of mismatched pairs: the probability that the response of a pair comes from a different unit than its predictor.

## The question

No paper states this question with a precise form, so what follows is the question the five sources in hand leave, stated so that an answer could be recognized. The classification of what each says below is the wiki's reading of the five; the facts it rests on are cited.

The setting the question names: $n$ training pairs $(x_i, y_i)$ drawn from two modalities, of which a fraction $\nu$ are mismatched — the record of one modality comes from a different unit than the record of the other — yet each mismatched pair still shares a coarse category: the two records belong to the same class, though not to the same unit. Training produces a joint embedding of the two modalities, and the question is what fraction of correctly paired examples, $1-\nu$ or the count $n(1-\nu)$, is needed for the embedding to be usable — for retrieval or transfer to work — as a function of the coarse categories the mismatched pairs share, the number of categories, the size of the data, and the encoders.

Three things a precise statement would have to fix that no source in hand does:

- What "align" means: retrieval accuracy on held-out pairs, transfer accuracy of the representation, or a bound on the estimation error of a parameter of the joint distribution. The three differ across the sources below and no source compares them.
- What a mismatched pair "shares" beyond the coarse category: in [[mazumder2022linear]] the mismatched record's response is simply a different record's response, with the data deterministic and no distribution assumed for it; in [[slawski2019pseudo]] it is drawn from the marginal distribution of $y$, so it shares only that distribution and nothing of the unit. The question's setting is between the two — the mismatched pair shares a category but not a unit, so its records are dependent through the category in a way neither source's model has.
- Whether the fraction is a threshold at all: [[slawski2019pseudo]] reports the practice limit of its estimator at a mismatch fraction of about $0.7$ while its theory tolerates any constant fraction, and [[jia2021scaling]] reports that scale makes up for the noise of web pairs, without reporting a fraction; the wiki's reading is that these pull in different directions, and no source joins them.

## What is known

- [[mazumder2022linear]] gives the exact-recovery side. A local search over permutations converges linearly to an objective at most a constant multiple of the noise level, detects the support of the true permutation, and its estimator of the coefficients has squared error of order $(r+d)$ times the noise variance over $n$ — provided the sample size grows like $dr^2$ over the log of $n$ and, crucially, the responses of mismatched records are separated from their originals by a gap $L$.

![[Local search recovers the permutation and coefficients of a mismatched linear regression]]

The separation is where this leaves the question's setting: it requires that for every mismatched record the response differs from the original response by at least $L$, which is a property of the values $y_i$, not of the category structure. When a mismatched pair shares its coarse category, the two records have similar — often nearly equal — features and responses, and the separation the assumption needs is exactly what the shared category removes; the wiki's reading is that the theorem does not apply in the question's setting, and the source does not consider that setting.

- [[slawski2019pseudo]] gives the estimation side, and the only number in hand. The model is a shuffled linear regression in which the mismatch indicators are independent of the data with probability $\alpha_\star$; the conditional distribution of a mismatched response is the marginal of $y$, a two-component Gaussian mixture. A composite pseudo-likelihood is asymptotically normal at the standard rate and estimates $(\beta^\star, \sigma_\star^2, \alpha_\star)$ together, and the source reports that while the theory tolerates an arbitrary constant fraction of mismatches, in practice $\alpha_\star \approx 0.7$ is the limit.

![[The shuffled-regression pseudo-likelihood is asymptotically normal and estimates the mismatch fraction]]

The mismatch component of the mixture is the marginal distribution of the response: a mismatched pair shares the category distribution but carries no information tying the two records together beyond that. The wiki's reading is that this is the closest existing model to "the mismatched pair shares a coarse category" in a setting where the fraction can be estimated, and that its $0.7$ is a practical breakdown of one estimator on Gaussian data, not a threshold for alignment.

- [[yaras2026explaining]] gives the contrastive-training side: with parallel embeddings, an exponential temperature parameterization and a sufficiently large initial inverse temperature, the modality gap $\Delta$ closes no faster than one over the log squared, and at random initialization the gap grows, which the source attributes to the large amount of mismatched pairs caused by random initialization. The margin assumption of its lower bound is a positive gap between matched and mismatched pairs, which is a property of a trained, matched configuration; the source says the assumption "can be relaxed in practice" because the bound's conclusion is verified in experiments with many mismatched pairs.

![[The modality gap of a contrastive model with learnable temperature closes at most as fast as one over the log squared]]

![[At initialization, mismatched pairs enlarge the modality gap of a contrastive model]]

Neither statement is about the fraction of mismatched pairs: the first holds under a positive margin whatever the fraction may be, and the second is a statement at initialization where every pair is effectively untrained. What they give is a mechanism — mismatched pairs keep the modality apart at early training — and a rate that says closing the gap is slow, not a fraction at which alignment fails.

- [[jia2021scaling]] gives the empirical side: a dual-encoder trained with a contrastive loss on over a billion image–text pairs reaches state-of-the-art representations, and the source reads this as scale making up for the noise of web pairs. Its pairs are noisy in the paper's own sense — alt-texts that are irrelevant to the image or malformed, after frequency-based filtering of shared, rare-token and length-extreme texts — not permuted within a coarse category, and the source reports no noise fraction. The wiki's reading is that at fixed corpus size the noisy data is worse and scale is what recovers it (Section 6.2, Table 10); the source reports no noise fraction and no threshold.

## What a solution would have to show

A solution would have to give the fraction of correctly paired examples, or the number of mismatched pairs, at and below which training a joint embedding fails, as a function of measurable properties of the category structure the mismatched pairs share. Concretely:

- A statement in the setting of the question, naming each part: a model of the mismatched pairs that keeps the shared coarse category — the mismatched pair's two records drawn conditionally on the same category, as [[The shuffled-regression pseudo-likelihood is asymptotically normal and estimates the mismatch fraction]] does not — and a conclusion of the kind alignment needs, whether a bound on the estimation error of the joint embedding or a lower bound on retrieval or transfer accuracy. Neither [[mazumder2022linear]]'s separation nor [[slawski2019pseudo]]'s marginal mismatch has this shape; a solution would have to say what the shared category buys, and whether it buys enough to make the fraction bounded away from one.
- The two directions separately: a positive result — an algorithm and a bound that hold for a mismatch fraction above some value — and a negative result — an information-theoretic or computational barrier below a matching value. This two-directions framing is the wiki's proposal, not any source's. The sources in hand have one approximate fact each: the pseudo-likelihood of [[slawski2019pseudo]] tolerates any constant fraction in theory and breaks near $0.7$ in practice, and the local search of [[mazumder2022linear]] needs $n/\log n = \Omega(dr^2)$, which bounds the mismatch count $r$ by a constant when the sample size is near the identifiability threshold.
- A measurement that could falsify it, which is the wiki's proposal and not any source's: at a fixed number of categories and a fixed architecture, a sweep of the fraction of mismatched pairs whose records are drawn from the same category as the anchor's, on synthetic pairs where the ground truth is known, should move the point at which retrieval degrades; [[yaras2026explaining]]'s mechanism predicts the degradation is visible first in the modality gap at early training, and no source in hand reports the fraction of same-category mismatched pairs it trained on.

## Approaches tried

- **Filter the mismatched pairs.** [[han2024learning]] splits the training set into matched and mismatched subsets by the memorization effect — mismatched pairs have higher loss early — and rematches the mismatched subset by optimal transport to recover its semantic signal. It went as far as a method whose performance depends on the quality of its split; the source reports the noise ratios it trains on and no fraction at which training fails, and no guarantee, and the wiki's reading is that filtering answers a different question — which pairs to train on — than the fraction at which training works.
- **Down-weight rather than remove.** A soft-margin line of work keeps the mismatched pairs and down-weights them rather than removing them: [[han2024learning]] describes recent methods that introduce a soft margin to down-weight the mismatched subset, and [[han2023noisy]] sets its margin from a learned similarity score that a meta correction network provides for the noisy pairs. The wiki's reading is that it trades bias against the information in the mismatched pairs, with no statement of when the trade turns.
- **Change the objective so the gap closes.** [[yaras2026explaining]] schedules or reparameterizes the temperature and swaps features between modalities to break the parallel-embedding constraint, and reports the gap and the retrieval improve. It answers the mechanism, not the fraction: the source does not vary the fraction of mismatched pairs it trains on.
- **Scale through the noise.** [[jia2021scaling]] trains on a minimally filtered corpus — it relaxes most of the cleaning steps of Conceptual Captions and applies only minimal frequency-based filtering — and lets scale absorb the noise. It reports no noise fraction and no threshold; the wiki's reading is that it bounds the question from the other side — the fraction can be large and training can still work — without saying how large is too large.