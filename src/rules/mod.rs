//! Bundled rules (`thefuck/rules`). Each module ports one rule file and
//! exposes its module-level attributes as a [`RuleDef`].

use crate::types::RuleDef;

pub mod adb_unknown_command;
pub mod ag_literal;
pub mod apt_get;
pub mod apt_get_search;
pub mod apt_invalid_operation;
pub mod apt_list_upgradable;
pub mod apt_upgrade;
pub mod aws_cli;
pub mod az_cli;
pub mod brew_cask_dependency;
pub mod brew_install;
pub mod brew_link;
pub mod brew_reinstall;
pub mod brew_uninstall;
pub mod brew_unknown_command;
pub mod brew_update_formula;
pub mod cargo;
pub mod cargo_no_command;
pub mod cat_dir;
pub mod cd_correction;
pub mod cd_cs;
pub mod cd_mkdir;
pub mod cd_parent;
pub mod chmod_x;
pub mod choco_install;
pub mod composer_not_command;
pub mod conda_mistype;
pub mod cp_create_destination;
pub mod cp_omitting_directory;
pub mod cpp11;
pub mod dirty_untar;
pub mod dirty_unzip;
pub mod django_south_ghost;
pub mod django_south_merge;
pub mod dnf_no_such_command;
pub mod docker_image_being_used_by_container;
pub mod docker_login;
pub mod docker_not_command;
pub mod dry;
pub mod fab_command_not_found;
pub mod fix_alt_space;
pub mod fix_file;
pub mod gem_unknown_command;
pub mod git_add;
pub mod git_add_force;
pub mod git_bisect_usage;
pub mod git_branch_0flag;
pub mod git_branch_delete;
pub mod git_branch_delete_checked_out;
pub mod git_branch_exists;
pub mod git_branch_list;
pub mod git_checkout;
pub mod git_clone_git_clone;
pub mod git_clone_missing;
pub mod git_commit_add;
pub mod git_commit_amend;
pub mod git_commit_reset;
pub mod git_diff_no_index;
pub mod git_diff_staged;
pub mod git_fix_stash;
pub mod git_flag_after_filename;
pub mod git_help_aliased;
pub mod git_hook_bypass;
pub mod git_lfs_mistype;
pub mod git_main_master;
pub mod git_merge;
pub mod git_merge_unrelated;
pub mod git_not_command;
pub mod git_pull;
pub mod git_pull_clone;
pub mod git_pull_uncommitted_changes;
pub mod git_push;
pub mod git_push_different_branch_names;
pub mod git_push_force;
pub mod git_push_pull;
pub mod git_push_without_commits;
pub mod git_rebase_merge_dir;
pub mod git_rebase_no_changes;
pub mod git_remote_delete;
pub mod git_remote_seturl_add;
pub mod git_rm_local_modifications;
pub mod git_rm_recursive;
pub mod git_rm_staged;
pub mod git_stash;
pub mod git_stash_pop;
pub mod git_tag_force;
pub mod git_two_dashes;
pub mod go_run;
pub mod go_unknown_command;
pub mod gradle_no_task;
pub mod gradle_wrapper;
pub mod grep_arguments_order;
pub mod grep_recursive;
pub mod grunt_task_not_found;
pub mod gulp_not_task;
pub mod has_exists_script;
pub mod heroku_multiple_apps;
pub mod heroku_not_command;
pub mod history;
pub mod hostscli;
pub mod ifconfig_device_not_found;
pub mod java;
pub mod javac;
pub mod lein_not_task;
pub mod ln_no_hard_link;
pub mod ln_s_order;
pub mod long_form_help;
pub mod ls_all;
pub mod ls_lah;
pub mod man;
pub mod man_no_space;
pub mod mercurial;
pub mod missing_space_before_subcommand;
pub mod mkdir_p;
pub mod mvn_no_command;
pub mod mvn_unknown_lifecycle_phase;
pub mod nixos_cmd_not_found;
pub mod no_command;
pub mod no_such_file;
pub mod npm_missing_script;
pub mod npm_run_script;
pub mod npm_wrong_command;
pub mod omnienv_no_such_command;
pub mod open;
pub mod pacman;
pub mod pacman_invalid_option;
pub mod pacman_not_found;
pub mod path_from_history;
pub mod php_s;
pub mod pip_install;
pub mod pip_unknown_command;
pub mod port_already_in_use;
pub mod prove_recursively;
pub mod python_command;
pub mod python_execute;
pub mod python_module_error;
pub mod quotation_marks;
pub mod rails_migrations_pending;
pub mod react_native_command_unrecognized;
pub mod remove_shell_prompt_literal;
pub mod remove_trailing_cedilla;
pub mod rm_dir;
pub mod rm_root;
pub mod scm_correction;
pub mod sed_unterminated_s;
pub mod sl_ls;
pub mod ssh_known_hosts;
pub mod sudo;
pub mod sudo_command_from_user_path;
pub mod switch_lang;
pub mod systemctl;
pub mod terraform_init;
pub mod terraform_no_command;
pub mod test_py;
pub mod tmux;
pub mod touch;
pub mod tsuru_login;
pub mod tsuru_not_command;
pub mod unknown_command;
pub mod unsudo;
pub mod vagrant_up;
pub mod whois;
pub mod workon_doesnt_exists;
pub mod wrong_hyphen_before_subcommand;
pub mod yarn_alias;
pub mod yarn_command_not_found;
pub mod yarn_command_replaced;
pub mod yarn_help;
pub mod yum_invalid_operation;

/// All bundled rules.
pub const RULES: &[RuleDef] = &[
    adb_unknown_command::RULE,
    ag_literal::RULE,
    apt_get::RULE,
    apt_get_search::RULE,
    apt_invalid_operation::RULE,
    apt_list_upgradable::RULE,
    apt_upgrade::RULE,
    aws_cli::RULE,
    az_cli::RULE,
    brew_cask_dependency::RULE,
    brew_install::RULE,
    brew_link::RULE,
    brew_reinstall::RULE,
    brew_uninstall::RULE,
    brew_unknown_command::RULE,
    brew_update_formula::RULE,
    cargo::RULE,
    cargo_no_command::RULE,
    cat_dir::RULE,
    cd_correction::RULE,
    cd_cs::RULE,
    cd_mkdir::RULE,
    cd_parent::RULE,
    chmod_x::RULE,
    choco_install::RULE,
    composer_not_command::RULE,
    conda_mistype::RULE,
    cp_create_destination::RULE,
    cp_omitting_directory::RULE,
    cpp11::RULE,
    dirty_untar::RULE,
    dirty_unzip::RULE,
    django_south_ghost::RULE,
    django_south_merge::RULE,
    dnf_no_such_command::RULE,
    docker_image_being_used_by_container::RULE,
    docker_login::RULE,
    docker_not_command::RULE,
    dry::RULE,
    fab_command_not_found::RULE,
    fix_alt_space::RULE,
    fix_file::RULE,
    gem_unknown_command::RULE,
    git_add::RULE,
    git_add_force::RULE,
    git_bisect_usage::RULE,
    git_branch_0flag::RULE,
    git_branch_delete::RULE,
    git_branch_delete_checked_out::RULE,
    git_branch_exists::RULE,
    git_branch_list::RULE,
    git_checkout::RULE,
    git_clone_git_clone::RULE,
    git_clone_missing::RULE,
    git_commit_add::RULE,
    git_commit_amend::RULE,
    git_commit_reset::RULE,
    git_diff_no_index::RULE,
    git_diff_staged::RULE,
    git_fix_stash::RULE,
    git_flag_after_filename::RULE,
    git_help_aliased::RULE,
    git_hook_bypass::RULE,
    git_lfs_mistype::RULE,
    git_main_master::RULE,
    git_merge::RULE,
    git_merge_unrelated::RULE,
    git_not_command::RULE,
    git_pull::RULE,
    git_pull_clone::RULE,
    git_pull_uncommitted_changes::RULE,
    git_push::RULE,
    git_push_different_branch_names::RULE,
    git_push_force::RULE,
    git_push_pull::RULE,
    git_push_without_commits::RULE,
    git_rebase_merge_dir::RULE,
    git_rebase_no_changes::RULE,
    git_remote_delete::RULE,
    git_remote_seturl_add::RULE,
    git_rm_local_modifications::RULE,
    git_rm_recursive::RULE,
    git_rm_staged::RULE,
    git_stash::RULE,
    git_stash_pop::RULE,
    git_tag_force::RULE,
    git_two_dashes::RULE,
    go_run::RULE,
    go_unknown_command::RULE,
    gradle_no_task::RULE,
    gradle_wrapper::RULE,
    grep_arguments_order::RULE,
    grep_recursive::RULE,
    grunt_task_not_found::RULE,
    gulp_not_task::RULE,
    has_exists_script::RULE,
    heroku_multiple_apps::RULE,
    heroku_not_command::RULE,
    history::RULE,
    hostscli::RULE,
    ifconfig_device_not_found::RULE,
    java::RULE,
    javac::RULE,
    lein_not_task::RULE,
    ln_no_hard_link::RULE,
    ln_s_order::RULE,
    long_form_help::RULE,
    ls_all::RULE,
    ls_lah::RULE,
    man::RULE,
    man_no_space::RULE,
    mercurial::RULE,
    missing_space_before_subcommand::RULE,
    mkdir_p::RULE,
    mvn_no_command::RULE,
    mvn_unknown_lifecycle_phase::RULE,
    nixos_cmd_not_found::RULE,
    no_command::RULE,
    no_such_file::RULE,
    npm_missing_script::RULE,
    npm_run_script::RULE,
    npm_wrong_command::RULE,
    omnienv_no_such_command::RULE,
    open::RULE,
    pacman::RULE,
    pacman_invalid_option::RULE,
    pacman_not_found::RULE,
    path_from_history::RULE,
    php_s::RULE,
    pip_install::RULE,
    pip_unknown_command::RULE,
    port_already_in_use::RULE,
    prove_recursively::RULE,
    python_command::RULE,
    python_execute::RULE,
    python_module_error::RULE,
    quotation_marks::RULE,
    rails_migrations_pending::RULE,
    react_native_command_unrecognized::RULE,
    remove_shell_prompt_literal::RULE,
    remove_trailing_cedilla::RULE,
    rm_dir::RULE,
    rm_root::RULE,
    scm_correction::RULE,
    sed_unterminated_s::RULE,
    sl_ls::RULE,
    ssh_known_hosts::RULE,
    sudo::RULE,
    sudo_command_from_user_path::RULE,
    switch_lang::RULE,
    systemctl::RULE,
    terraform_init::RULE,
    terraform_no_command::RULE,
    test_py::RULE,
    tmux::RULE,
    touch::RULE,
    tsuru_login::RULE,
    tsuru_not_command::RULE,
    unknown_command::RULE,
    unsudo::RULE,
    vagrant_up::RULE,
    whois::RULE,
    workon_doesnt_exists::RULE,
    wrong_hyphen_before_subcommand::RULE,
    yarn_alias::RULE,
    yarn_command_not_found::RULE,
    yarn_command_replaced::RULE,
    yarn_help::RULE,
    yum_invalid_operation::RULE,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_matches_the_original_rule_files() {
        assert_eq!(RULES.len(), 169);
        let mut names: Vec<&str> = RULES.iter().map(|r| r.name).collect();
        names.dedup();
        assert_eq!(names.len(), RULES.len());
    }
}
