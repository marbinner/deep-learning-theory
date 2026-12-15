---
type: concept
summary: Recovering the causal variables behind observations, and the interventions or structure that make them identifiable.
home: "[[Feature learning]]"
prerequisites: ["[[Identifiability of learned representations]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Causal representation learning asks when the high-level causal variables behind observations can be recovered: without inductive biases an unsupervised model with a factorized latent prior is not identifiable, while polynomial reconstruction with a latent support of non-empty interior identifies the latents up to an affine map, and a hard intervention can identify the intervened coordinate up to shift and scaling.

**Causal representation learning** is the problem of learning the high-level variables of a causal system, and the relations among them, from low-level observations such as images or sensor measurements. [[scholkopf2021towards]] frame the problem this way and survey the causal models, assumptions and research directions that bear on it: the variables of a causal model are not given to the learner, and the observations are entangled views of them that an unknown decoder renders. The mathematical core is an identifiability question — which transformations of the hidden variables leave the distribution of the observations unchanged — and the results below record the main negative and positive answers for latent-variable models, from [[locatello2019challenging]] and from [[ahuja2023interventional]].

> [!notation]
> - $\varepsilon$ — the approximation error by which a map is approximated by a polynomial in Theorem A.8.

## Intuition

[[scholkopf2021towards]] describe the setting with a structural causal model whose variables generate an observation through a nonlinear map: the causal variables are the variables of the model, and an observation is a high-dimensional view of them. Because the map is unknown and many latent parametrizations can produce the same observations, learning a decoder that reconstructs the observations does not by itself decide which latent variables are the causal ones. The source distinguishes the causal factorization, whose factors are conditioned on their causal parents, from an entangled factorization, and identifies the recovery of the causal variables from low-level observations as the central problem of the area (Sections III–VI).

Any invertible transformation of the latent variables can be absorbed into the decoder, so the distribution of the observations alone is consistent with many latent spaces. [[locatello2019challenging]] make this precise under the common assumption that the latent prior factorizes, and [[scholkopf2021towards]] state that recovering the exogenous noise variables from i.i.d. observations is ill-defined for the same reason. The obstruction is not that an optimization algorithm fails; it is that the model class contains equivalent descriptions of the same data.

Structure that breaks the equivalence comes from outside the marginal distribution of the observations. One source is the geometry of the latent support: if the support has non-empty interior and the decoder is a polynomial, [[ahuja2023interventional]] show that a reconstruction autoencoder fixes the representation up to an affine map. Another source is intervention: the geometric signature of a hard intervention, in which one latent coordinate is held fixed while the others vary, removes the remaining mixing for that coordinate in the theorems of [[ahuja2023interventional]]. [[scholkopf2021towards]] discuss the broader principles — independent causal mechanisms, sparse mechanism shift, and invariance across environments — that motivate using interventions and changes of distribution as inductive biases for causal representation learning.

## The smallest model that shows it

The negative direction is visible with two or more latent coordinates. Take a latent vector whose density is a product of one-dimensional densities, and suppose an observation is an injective image of it. [[locatello2019challenging]] construct infinitely many bijections of the latent support whose Jacobian mixes every coordinate pair almost everywhere and which preserve the latent distribution; after composing the decoder with one of them, the observations have exactly the same distribution while the latent coordinates are completely entangled. The result is stated as [[A factorized latent distribution admits completely entangled reparametrizations]], and the source's discussion uses it to argue that unsupervised disentanglement needs inductive biases on both the model and the data.

The positive direction is smallest with a polynomial decoder and a single intervention. [[ahuja2023interventional]] first show that exact reconstruction on a latent support with non-empty interior already determines the representation up to an affine map, and then constrain one encoder coordinate to be constant on the interventional support. With a hard intervention fixing one latent coordinate, the remaining affine ambiguity in that encoder coordinate collapses to a shift and a scale; the theorem is [[An encoder constant on the interventional support identifies the intervened latent up to shift and scaling]]. The source motivates the intervention condition on rendered images of two balls, where an intervention on a coordinate is read from the geometry of the interventional support.

## Formal statement

The formal setup used on this page is due to [[ahuja2023interventional]], who model an observation as an injective image of a latent variable and consider an encoder and decoder that reconstruct observations on the observational and interventional supports. The definition below fixes the latent variable, the decoder, the two supports and the autoencoder that the theorems concern.

![[Causal representation model (definition)]]

The negative result is from [[locatello2019challenging]]: with a factorized latent prior in more than one dimension, the latent distribution admits measure-preserving reparametrizations that mix all coordinates, so the coordinates are not determined by the distribution of the latents.

![[A factorized latent distribution admits completely entangled reparametrizations]]

The positive results are from [[ahuja2023interventional]]. The first needs the polynomial decoder and the support condition to identify the latent up to an affine transformation; the second adds a hard intervention on one latent coordinate and a constraint on one encoder coordinate to identify the intervened coordinate up to a shift and scaling. The conditions that each result assumes are listed in the notes.

![[A polynomial reconstruction autoencoder identifies the latents up to an affine transformation]]

![[An encoder constant on the interventional support identifies the intervened latent up to shift and scaling]]

## Evidence and limits

The theorems are population statements about models that satisfy their equations exactly. [[ahuja2023interventional]] prove them for an autoencoder that solves the reconstruction identity on the observational and interventional supports, not for an autoencoder trained on a finite sample or found by gradient descent, and the conclusion is an equivalence class rather than a single parameter vector. The source's Section 7 describes a two-step procedure that first minimizes a reconstruction objective and then fits a map to enforce Constraint 5.1, and its experiments in Section 8 train such autoencoders on polynomial-decoder data and on rendered images of two balls; they measure linear fit with a linear-regression score and permutation, shift and scaling fit with the mean correlation coefficient, and the paper reports values consistent with the theorem's predictions.

The assumptions are substantial. The decoder in the affine and intervention theorems is a finite-degree polynomial with full-column-rank coefficients, and the latent support in the observational or interventional distribution must have non-empty interior; the intervention theorem also requires the unintervened latent support to have non-empty interior ([[ahuja2023interventional]], Assumptions 4.1, 4.2 and 5.2). For the intervention result, the source extends the argument beyond polynomials only approximately and only when sufficiently many interventions per latent are available; for affine identification it also gives an approximate extension to maps that are $\varepsilon$-approximable by a polynomial (Theorem A.8). Its image experiments show the fit improving with the number of interventions per latent ([[ahuja2023interventional]], Section 4, Section 5.1 and Section 8). On the negative side, [[locatello2019challenging]] prove the construction for factorized priors and say they expect an extension to non-factorizing priors but do not prove it; they also note that real data may have structure that suitable inductive biases can exploit.

The negative result of [[locatello2019challenging]] concerns arbitrary generative models with a factorized latent prior, and that paper says that real-world generative models may have structure that suitable inductive biases can exploit (Section 3). The positive results of [[ahuja2023interventional]] are stated for a population autoencoder that solves the reconstruction identity under their support, decoder and intervention conditions. [[scholkopf2021towards]] describe the recovery of causal variables from high-dimensional observations as an open problem and survey the roles that interventions, independent mechanisms and changes across environments might play; the theorems of [[ahuja2023interventional]] cover one tractable formulation of it, with a polynomial decoder or support conditions rather than a general neural network.

## Relation to other ideas

On this wiki the question belongs with [[Identifiability of learned representations]], which treats the general problem of when data determine a learned representation up to an equivalence relation. The impossibility result of [[locatello2019challenging]] is the negative side of that question, and the affine and coordinate-wise conclusions of [[ahuja2023interventional]] are two particular equivalence classes — [[Affine identifiability]] and [[Coordinate identifiability up to shift and scaling]] — that narrow the class further than the general nonlinear indeterminacy.

The intervention used here should be distinguished from the intervention in [[Causal abstraction]], which acts on the representation of a trained network or on its high-level model to test whether the model is faithful, not on the data-generating process that produced the observations. [[scholkopf2021towards]] present causal representation learning as a program for learning variables that support intervention, planning and reasoning; the theorems of [[ahuja2023interventional]] are statements about recovering those variables under a given latent causal model, not about discovering the model from data.

When a representation is determined only up to an affine map or a permutation, a coordinate has meaning only relative to that map, which bears on the [[Linear representation hypothesis]] and on dictionary methods such as [[Sparse autoencoders]]; [[scholkopf2021towards]] also connect the causal view to the search for representations whose components are separately manipulable. The causal representation learning results here do not show that a particular trained network learns such variables, and [[ahuja2023interventional]] state their guarantees for the population autoencoder and the experiments described above.
