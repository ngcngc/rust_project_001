# **************  GIT TUTORIAL *************

# create a new repository on the command line


```bash 
git init
git add .
git commit -m "first commit"
git branch -M main
git remote add origin https://github.com/ngcngc/rust_project_001.git
git push -u origin main
```


# push an existing repository from the command line

```bash 
git remote add origin https://github.com/ngcngc/rust_project_001.git
git branch -M main
git push -u origin main
```

# add file README.md
```bash 

echo "# rust_project_001" >> README.md 
```


# Clone-pull-status-branch 

```bash 
git clone https://github.com/ngcngc/rust_project_001.git 
```  
| Clone the repository for the first time |

```bash 

git pull
```                                                    
| Fetch the latest updates from the remote (after cloning) |

```bash 

git status 
```                                                 
| Check the current status |

```bash 

git branch    
```                                              
| View the current branch |


# This error occurs because the GitHub repository contains commits that
 you don't have locally (possibly because the `git_tutorial.pdf` file was deleted previously).

To resolve this, you have two options:

 **Option 1: Merge (Recommended — keeps history)**
Run this command to pull the changes from GitHub, then push again:

git pull origin main --allow-unrelated-histories

Then resolve any conflicts (if any), commit, and push:

```bash 
git add .
git commit -m "text"
git push -u origin main
```


 **Option 2: Force Push (Overwrite — loses remote history)**
If you want to **completely overwrite** the remote repository with your local code
 (use this if you don't care about old files on the remote):

```bash
git push -u origin main --force
```


> **Warning:** `--force` will delete any changes on the remote that you haven't pulled yet.
 Only use this when you are sure you want to overwrite.

# Push Code to Git Daily

If you are working with Git and want to push code to your repository every day:

# Manual Method
Each day, after finishing your work, run the following commands:

```bash 

git add .
git commit -m "Update work for [day/month/year]"
git push origin <branch-name>
```

# Automated Method
You can create a script (e.g., `daily-push.sh`) to automate the commit and push process:

```bash 

#!/bin/bash
git add .
git commit -m "Auto-commit: $(date '+%Y-%m-%d')"
git push origin <branch-name>
```

After creating the script, you can use a **Cron Job** to run it at a specific time each day:

```bash 

crontab -e
```

# Add the following line to run the script every day at 10:00 AM:

```bash 

0 10 * * * /path/to/daily-push.sh
```

**Important Notes for the Automated Method:**
1. **Make the script executable:** Run `chmod +x daily-push.sh` before using it.
2. **SSH Keys:** Ensure your SSH keys are set up correctly so that `git push` doesn’t ask for a username/password in the cron job.
3. **Conflicts:** Automated pushes may fail if there are remote changes that haven’t been pulled. Consider adding `git pull --rebase` at the start of your script if you are collaborating.

# Common Git Status Icons in VS Code
|Icon	|Meaning				    |Description									             |
|:------|:--------------------------|:-----------------------------------------------------------|															
|																		 						 |	
|M		|Modified					|File has been changed since the last commit				 | 
|U		|Untracked					|New file, not yet tracked by Git							 |
|A		|Added						|File has been staged (git add) and is ready to commit		 | 
|D		|Deleted					|File has been removed from the folder but not yet committed | 
|R		|Renamed					|File has been renamed									     |
|C		|Copied						|File has been copied                                        |
|DD		|Deleted (both)				|Conflict: file was deleted in both branches                 | 
|UU		|Unmerged (both)			|Conflict: both sides modified the same lines                |
|AU		|Unmerged (add/modify)		|Conflict: one side added the file, the other modified it    |
|UD		|Unmerged (modify/delete)	|Conflict: one side modified, the other deleted              |
|DU		|Unmerged (deleted/add)		|Conflict: one side deleted, the other added                 |

```text
Sytax create table:

| Left | Center | Right |
|:-----|:------:|------:|
| 1    |   2    |     3 |
| 4    |   5    |     6 |
```

# Tips:
```text
- Click on each icon in the Source Control panel to filter by status
- Green files = added / staged
- Orange files = modified
- Red files = deleted
```