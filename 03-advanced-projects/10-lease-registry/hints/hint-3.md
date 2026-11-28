# Technical guidance

Exclusive ranges need one consistent endpoint convention. Resource identity alone is not evidence that a lease still belongs to the caller. Treat deadline arithmetic failure as an error before changing the registry.
