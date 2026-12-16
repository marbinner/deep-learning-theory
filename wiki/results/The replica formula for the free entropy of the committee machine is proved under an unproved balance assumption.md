---
type: result
summary: For a two-layer teacher-student model on Gaussian inputs with a finite number of hidden units, the replica formula for the free entropy is proved by adaptive interpolation under one unproved technical assumption.
rigor: proved
kind: theorem
provenance: published
source: "[[aubin2019committee]]"
locator: "Theorem 3.1; Assumption 1 (Section 5.3); Remark 3.2"
assumes: ["[[Teacher committee machine on Gaussian inputs]]", "[[Proportional growth of the sample and the input dimension]]", "[[Bayes-optimal setting]]"]
independent-of: [initialization, objective]
models: ["[[Committee machine]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a [[Committee machine (definition)|committee machine]] teacher with $K$ hidden units whose labels are the votes it casts on [[Isotropic Gaussian covariates|isotropic Gaussian]] inputs, the teacher's weights drawn i.i.d. from a known prior $P_0$ with bounded support, as in [[Teacher committee machine on Gaussian inputs]], with an arbitrarily small Gaussian regularizing noise of variance $\Delta > 0$ added to the output of the general model, as in Eq. (7) of [[aubin2019committee]]; this is the model of Theorem 3.1 under hypotheses (H1)–(H3), which the source adds because "in general this regularizing noise is needed for the free entropy limit to exist". Let the number of examples grow with the number of input dimensions, their ratio fixed, as in [[Proportional growth of the sample and the input dimension]], and let the student know the prior, so it computes the Bayes-optimal posterior, as in [[Bayes-optimal setting]]. Then the limit of the expected free entropy of the posterior of the teacher's weights, per input dimension, equals the extremum of the replica-symmetric potential. In the source's letters, the teacher has $n$ input dimensions and there are $m$ examples, so the $n$ teacher weight vectors run over the input dimension and the $m$ examples over the sample index, and $\alpha = m/n$ is fixed:

$$\lim_{n\to\infty} \frac{1}{n}\,\mathbb{E}\log \mathcal{Z}_n = \sup_{r \in \mathcal{S}^+_K} \inf_{q \in \mathcal{S}^+_K(\rho)} f_{\mathrm{RS}}(q, r),$$

where $f_{\mathrm{RS}}$ is assembled from the free entropies of two $K$-dimensional auxiliary estimation problems, Eqs. (9) and (3)–(4) of the source, and $K$ is the number of hidden units of the teacher, as in [[Committee machine (definition)]]: the source's $n$ is the wiki's $d$, the number of input dimensions, its $m$ is the wiki's $n$, the number of examples, and its sample complexity $\alpha = m/n$ is the load of [[Proportional growth of the sample and the input dimension]]. The theorem holds under one further assumption, Assumption 1 of the source: a monotonicity condition, Eq. (29) of the source, on the map that the state evolution of the overlap defines, which the source calls technical and unproved. Its own footnote says that a later improvement of the adaptive interpolation method for finite-rank models circumvents this assumption. Remark 3.2 of the source relaxes the hypotheses: the bounded support of (H1) to the existence of a second moment of $P_0$, the smoothness of (H2) can be dropped — which includes the committee machine with its sign activation among the models the hypotheses admit — and the Gaussianity of (H3) to i.i.d. entries of mean zero, unit variance and finite third moment; and, for discrete outputs such as the committee machine's, it gives the replica formula as the limit $\Delta \to 0$ of the one of Theorem 3.1.

```quote
Suppose (H1), (H2) and (H3), and Assumption 122 2 Since the publication of this work the adaptive interpolation method used in this paper has been improved for finite-rank models and can now circumvent this artificial hypothesis, see [35] and [36].. Then for the model (7) with kernel (8) the limit of the free entropy is: [...] This theorem extends the recent progress for generalized linear models of [11], which includes the case $K=1$ of the present contribution, to the phenomenologically richer case of two-layers problems such as the committee machine. The proof sketch based on an adaptive interpolation method recently developed in [24] is outlined in sec. 5 and the details can be found in sec. A. [...] Note that, following similar approximation arguments as in [11], the hypothesis (H1) can be relaxed to the existence of the second moment of the prior; thus covering the Gaussian case, (H2) can be dropped (and thus include model (1) and its $\text{ sign}(\cdot)$ activation) and (H3) extended to data matrices $X$ with i.i.d. entries of zero mean, unit variance and finite third moment.
```

> [!notation]
> - $\mathcal{Z}_n$ — the partition function of the posterior of the teacher's weights given the training sample, Eq. (5) of the source; this is the source's normalizing constant, and the free entropy here is its expectation per input dimension.
> - $\Delta$ — the variance of the Gaussian regularizing noise that the source adds to the output of its general model, Eq. (7); $\Delta > 0$ in Theorem 3.1, and for discrete outputs Remark 3.2 gives the replica formula as the limit $\Delta \to 0$.
> - $\alpha$ — the source's sample complexity, the number of examples per input dimension, $\alpha = m/n$ of the source; the wiki's $d$ and $n$ are the source's $n$ and $m$.
> - $\mathcal{S}^+_K$ — the cone of $K \times K$ positive semi-definite matrices.
> - $\rho$ — the second-moment matrix of the teacher's weights under the prior $P_0$, written `Q^0` elsewhere in the source.
> - $f_{\mathrm{RS}}$ — the replica-symmetric potential of Eq. (9) of the source.
> - $r$, $q$ — the two order parameters of the potential: $r$ the channel gain of the first auxiliary problem and $q$ the overlap matrix of the second, Eqs. (3) and (4) of the source.

## Proof

In the source, Section 5 and Appendix A, by the adaptive interpolation method: an interpolation path between the model of interest and a solvable one, the variation of the free entropy along it, the concentration of the overlap (Proposition 5.3), the fundamental sum rule (Proposition 5.4) and matching lower and upper bounds on the free entropy (Propositions 5.6 and 5.7). The proof needs Assumption 1 through Lemma 5.5, to make the map of the interpolation variable to the overlap a continuously differentiable diffeomorphism with Jacobian determinant at least one, which Proposition 5.3 (overlap concentration) requires; both matching bounds, Propositions 5.6 and 5.7, are then proved under it.

## Remarks

- The proof is for the Bayes-optimal setting and for Gaussian inputs. Remark 3.2 extends the data hypothesis to i.i.d. entries with a finite third moment by the same approximation arguments as in the single-layer paper, but the extension of the theorem's statement itself to non-Gaussian inputs is what the source does not prove; the source's Section 3.4 says the overlap concentration "remains rigorously valid only in the presence of an additional (possibly infinitesimal) side-information".
- The theorem is about the free entropy. The generalisation error is read off its extremiser $q^\star$ through Eq. (11) of the source, which the source says the replica method expects and which its Appendix C evaluates for $K = 2$.
- The statement is about the free entropy of the Bayes-optimal posterior of the teacher's weights, a property of the model and that posterior; the source does not state it as independent of any learning algorithm, and the algorithmic question — whether an efficient algorithm reaches the error — is taken up separately by the AMP algorithm of Section 3.5.
- The source's proof does not extend easily to a student and a teacher of different widths, and the joint scaling $\alpha = \Theta(1)$ with $K/n = \Theta(1)$ — the hidden layer of the same order as the input dimension — is an important open case, which the source says is challenging even for the non-rigorous replica method (Section 6).