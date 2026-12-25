use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TaccSettings {
    pub host: String,
    pub username: String,
    pub allocation: String,
    pub remote_case_root: String,
    pub openfoam_module: String,
    pub queue: String,
    pub nodes: usize,
    pub tasks_per_node: usize,
    pub walltime: String,
    pub launcher: String,
}

impl Default for TaccSettings {
    fn default() -> Self {
        Self {
            host: "ls6.tacc.utexas.edu".to_string(),
            username: "user".to_string(),
            allocation: "TG-AST0001".to_string(),
            remote_case_root: "/scratch/rocket_autodesigner".to_string(),
            openfoam_module: "openfoam/2412".to_string(),
            queue: "normal".to_string(),
            nodes: 1,
            tasks_per_node: 56,
            walltime: "02:00:00".to_string(),
            launcher: "ibrun".to_string(),
        }
    }
}

/// Generate a SLURM batch submission script matching TACC Lonestar6/Stampede conventions.
pub fn generate_slurm_script(
    job_name: &str,
    remote_case_dir: &str,
    application: &str,
    settings: &TaccSettings,
) -> Result<String, String> {
    let launcher = settings.launcher.trim();
    if !matches!(launcher, "ibrun" | "srun") {
        return Err(format!(
            "Unsupported SLURM MPI launcher '{launcher}'; choose 'srun' or 'ibrun'."
        ));
    }
    if settings.host.trim().is_empty() || settings.allocation.trim().is_empty() {
        return Err("Enter the cluster login host and allocation first.".to_string());
    }
    let total_tasks = settings.nodes.max(1) * settings.tasks_per_node.max(1);
    Ok(format!(
        "#!/bin/bash\n\
        #SBATCH -J {job_name}\n\
        #SBATCH -o {job_name}.o%j\n\
        #SBATCH -e {job_name}.e%j\n\
        #SBATCH -p {}\n\
        #SBATCH -N {}\n\
        #SBATCH -n {total_tasks}\n\
        #SBATCH -t {}\n\
        #SBATCH -A {}\n\
        \n\
        module load {}\n\
        cd {remote_case_dir}\n\
        decomposePar\n\
        {launcher} -n {total_tasks} {application} -parallel\n\
        reconstructPar -latestTime\n",
        settings.queue,
        settings.nodes.max(1),
        settings.walltime,
        settings.allocation,
        settings.openfoam_module,
    ))
}
