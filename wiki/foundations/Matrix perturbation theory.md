---
type: foundation
summary: "How the eigenvalues and eigenvectors of a symmetric matrix move when the matrix is perturbed."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> When a symmetric matrix is changed by a symmetric perturbation, each eigenvalue moves by at most the operator norm of the perturbation, the sine of the angle between the eigenvector of a separated eigenvalue and its perturbed counterpart is at most twice the perturbation norm over the gap between that eigenvalue and the rest of the spectrum, and a simple eigenvalue shifts to first order by the Rayleigh quotient of the perturbation in its eigenvector.

**Matrix perturbation theory** asks how the eigenvalues and eigenvectors of a matrix change when the matrix is changed by a small amount. For a real symmetric matrix the basic answers are deterministic bounds: Weyl's inequality bounds the movement of every eigenvalue by the operator norm of the perturbation, the Davis–Kahan theorem bounds the sine of the angle between an eigenvector and its perturbed counterpart by twice the perturbation norm over the gap around the unperturbed eigenvalue, and for a simple eigenvalue an expansion gives the leading shift as the quadratic form of the perturbation in the eigenvector. This page collects the statements used elsewhere in the wiki when a matrix that comes from data is compared with an unperturbed or population matrix. They are classical results of matrix analysis; the survey of [[alam2025brief]] gives a wider account, and the forms kept here are stated in [[eldridge2018unperturbed]], [[yu2015useful]] and [[tran2026regional]].

## Definition

![[Matrix perturbation (definition)]]

For a real symmetric matrix the spectral theorem gives real eigenvalues and an orthonormal basis of eigenvectors, and a perturbation asks how both change. The size of the perturbation is measured by the operator norm, which for a symmetric matrix is its largest absolute eigenvalue. The statements below are facts about real symmetric matrices, not about a model system, dataset or training algorithm: their notes record this by listing every part of a learning setup under `independent-of`, and no model system or architecture is named.

## Facts used in this wiki

**The eigenvalues move by at most the norm of the perturbation.** This is Weyl's inequality, the basic worst-case bound on the eigenvalue shift.

![[Weyl's inequality bounds the shift of every eigenvalue by the norm of the perturbation]]

The bound pairs the eigenvalues in decreasing order, counts multiplicity, and depends on the perturbation only through its operator norm. It is sharp when the perturbation acts along an eigenvector, but it does not use the relation between the perturbation and the unperturbed eigenvectors, which is why [[eldridge2018unperturbed]] and [[tran2026regional]] study bounds that are tighter for a random or otherwise non-adversarial perturbation.

**The sine of the angle of a separated eigenvector is at most twice the perturbation over the gap.** The Davis–Kahan theorem makes the sine of the angle between an unperturbed eigenvector and its perturbed counterpart at most twice the perturbation norm divided by the gap that separates the eigenvalue from its neighbours; the angle is therefore small when the perturbation is small compared with the gap.

![[A population eigenvalue gap bounds the angle between perturbed eigenvectors]]

The gap in the denominator is a gap between the eigenvalues of the unperturbed matrix alone, as in the variant of [[yu2015useful]]; the classical form stated by [[eldridge2018unperturbed]] uses a gap between perturbed and unperturbed eigenvalues. When the eigenvalue has multiplicity, or its gap is not positive, the bound says nothing. The source also gives a subspace version and an extension to singular vectors of general real matrices.

**A simple eigenvalue has a first-order shift.** When the eigenvalue is simple, the perturbation series has an explicit leading term.

![[A simple eigenvalue shifts at first order by the perturbation in its eigenvector]]

The leading term is the quadratic form of the perturbation in the unperturbed eigenvector, also called its Rayleigh quotient, and the remainder is of order the squared perturbation norm over the gap. The expansion is asymptotic as the perturbation norm goes to zero, and [[tran2026regional]] notes that the expansion is useful only when the remainder of order the squared perturbation norm over the gap is sufficiently small, a condition that it says is often too restrictive in applications. The survey of [[alam2025brief]] sets these bounds among broader perturbation results for eigenvalues, eigenvectors and invariant subspaces of matrices and operators.

## Where it is used

- [[Singular value decomposition]]: the singular values of a matrix are the square roots of the eigenvalues of its Gram matrix, so Weyl's inequality bounds how singular values move under a perturbation, and the singular-vector version of the Davis–Kahan theorem applies to the right singular vectors.
- [[The conjugate kernel after fixed first-layer gradient steps has a spike with the predicted eigenvalue and label alignment]] uses Weyl's inequality and the Davis–Kahan theorem in its proof to transfer a spike and its eigenvector alignment from a Gaussian surrogate to the trained conjugate kernel.
