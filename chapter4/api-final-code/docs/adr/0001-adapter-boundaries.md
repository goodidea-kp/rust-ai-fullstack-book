# ADR 0001: Adapter Boundaries and Composition Root

Date: 2025-10-09
Status: Accepted
Deciders: Team
Technical Story: S1.0, S3.0

## Context
We isolate the HTTP adapter (ApiImpl) from domain/service/repository. This reduces extraneous cognitive load (The Programmer’s Brain) and provides clear beacons:
- ApiImpl: I/O mapping and HTTP concerns only
- Service: business rules, orchestrations
- Repository: persistence and SQLx interactions
- main.rs: composition root that wires components

## Decision
- Keep ApiImpl thin: no business logic or DB calls; only map DomainAccount ↔ OpenAPI models and delegate to DynAccountService.
- Maintain explicit mapping functions that consume domain types at the boundary to simplify ownership.
- Keep main.rs thin and descriptive.
- Repository stays the sole place for SQL and DB row ↔ domain mapping.

## Consequences
- Easier onboarding (clear module beacons)
- Lower cognitive load while navigating the codebase
- Faster local reasoning about ownership and lifetime at boundaries
- Tests can target each layer with focused feedback loops

## Alternatives Considered
- Mixing HTTP and service logic: rejected (increases cognitive load, reduces testability)
- Direct DB usage in handlers: rejected (breaks layering, complicates ownership and error handling)
