use crate::{
    project::ProjectContext,
    project_open::ApplicationProjectInspector,
    project_resource::{ProjectDataCompatibility, ProjectDataConsistency},
    project_save::{ApplicationProjectSaver, ApplicationSaveResult},
    project_save_as::ApplicationProjectSaveAs,
};

/// Unified Consumer/Application boundary for Project lifecycle operations.
///
/// The Framework owns Project lifecycle and persistence ordering, while the
/// Application owns the meaning and storage format of data under application/.
pub trait ApplicationProjectAdapter {
    type Error: std::fmt::Display;

    /// Prepare application state for a new project without requiring a storage location.
    /// The default implementation preserves compatibility with existing adapters.
    fn initialize_unsaved_project(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn initialize_project(&mut self, context: &ProjectContext) -> Result<(), Self::Error>;

    /// Inspect compatibility without changing active state or persisted data.
    fn inspect_project_data(
        &mut self,
        context: &ProjectContext,
        stored_data_version: Option<&str>,
    ) -> Result<ProjectDataCompatibility, Self::Error>;

    /// Inspect consistency without changing active state or persisted data.
    fn check_project_consistency(
        &mut self,
        context: &ProjectContext,
    ) -> Result<ProjectDataConsistency, Self::Error>;

    /// Inspect a committed generation using its isolated application directory.
    /// The project_root remains the stable project location for shared resources.
    /// None means the adapter has not opted in to generation-aware opening.
    /// Implementations must not modify active state or persisted data during inspection.
    fn inspect_project_data_generation(
        &mut self,
        _project_root: &ProjectContext,
        _generation: &ProjectContext,
        _stored_data_version: Option<&str>,
    ) -> Result<Option<(ProjectDataCompatibility, ProjectDataConsistency)>, Self::Error> {
        Ok(None)
    }

    /// Read and activate the inspected project data, replacing active Application
    /// state only on success. On error, preserve active state and persisted data.
    /// project_root locates shared resources; data_context locates Application data
    /// (the root for legacy storage, the validated generation for generation storage).
    /// stored_data_version is the version from the inspected project metadata.
    fn open_project_data(
        &mut self,
        project_root: &ProjectContext,
        data_context: &ProjectContext,
        stored_data_version: Option<&str>,
    ) -> Result<(), Self::Error>;

    fn save_project_data(
        &mut self,
        context: &ProjectContext,
        save_id: &str,
    ) -> Result<ApplicationSaveResult, Self::Error>;

    /// Opt in to isolated generation staging. The destination is a staging
    /// ProjectContext; write only beneath destination.application_directory().
    /// None means this adapter supports only the legacy save path.
    /// Implementations must not mutate the active project or committed data.
    fn save_project_data_staged(
        &mut self,
        _source: &ProjectContext,
        _destination: &ProjectContext,
        _save_id: &str,
    ) -> Result<Option<ApplicationSaveResult>, Self::Error> {
        Ok(None)
    }

    /// Validate the staged application payload before publishing a generation.
    /// Return Some(()) only after verifying the saved payload; None means
    /// validation is unsupported and the generation must not be committed.
    /// Validation must not mutate persisted data.
    fn validate_project_data_staged(
        &mut self,
        _project_root: &ProjectContext,
        _destination: &ProjectContext,
        _stored_data_version: Option<&str>,
    ) -> Result<Option<()>, Self::Error> {
        Ok(None)
    }

    fn save_project_data_as(
        &mut self,
        source: Option<&ProjectContext>,
        destination: &ProjectContext,
        save_id: &str,
    ) -> Result<ApplicationSaveResult, Self::Error>;
}

/// Adapts the unified public lifecycle boundary to the focused internal
/// Save/Open/Save As traits without duplicating Application logic.
pub struct ProjectAdapterBridge<'a, A> {
    application: &'a mut A,
}

impl<'a, A> ProjectAdapterBridge<'a, A> {
    pub fn new(application: &'a mut A) -> Self {
        Self { application }
    }

    pub fn initialize_project(&mut self, context: &ProjectContext) -> Result<(), A::Error>
    where
        A: ApplicationProjectAdapter,
    {
        self.application.initialize_project(context)
    }
}

impl<A: ApplicationProjectAdapter> ApplicationProjectInspector for ProjectAdapterBridge<'_, A> {
    type Error = A::Error;

    fn inspect_project_data(
        &mut self,
        context: &ProjectContext,
        stored_data_version: Option<&str>,
    ) -> Result<ProjectDataCompatibility, Self::Error> {
        self.application
            .inspect_project_data(context, stored_data_version)
    }

    fn check_project_consistency(
        &mut self,
        context: &ProjectContext,
    ) -> Result<ProjectDataConsistency, Self::Error> {
        self.application.check_project_consistency(context)
    }
}

impl<A: ApplicationProjectAdapter> ApplicationProjectSaver for ProjectAdapterBridge<'_, A> {
    type Error = A::Error;

    fn save_project_data(
        &mut self,
        context: &ProjectContext,
        save_id: &str,
    ) -> Result<ApplicationSaveResult, Self::Error> {
        self.application.save_project_data(context, save_id)
    }
}

impl<A: ApplicationProjectAdapter> ApplicationProjectSaveAs for ProjectAdapterBridge<'_, A> {
    type Error = A::Error;

    fn save_project_data_as(
        &mut self,
        source: Option<&ProjectContext>,
        destination: &ProjectContext,
        save_id: &str,
    ) -> Result<ApplicationSaveResult, Self::Error> {
        self.application
            .save_project_data_as(source, destination, save_id)
    }
}
