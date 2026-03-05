use anchor_lang::prelude::*;

declare_id!("LMS1111111111111111111111111111111111111111");

#[program]
pub mod brazil_lms {
    use super::*;

    pub fn initialize_student(ctx: Context<InitializeStudent>, name: String) -> Result<()> {
        let student_profile = &mut ctx.accounts.student_profile;
        student_profile.owner = *ctx.accounts.signer.key;
        student_profile.name = name;
        student_profile.completed_lessons = 0;
        student_profile.is_graduated = false;
        student_profile.enrolled_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn complete_lesson(ctx: Context<CompleteLesson>, lesson_id: u8) -> Result<()> {
        let student_profile = &mut ctx.accounts.student_profile;
        
        // Simple logic: Ensure lesson_id is logical
        if lesson_id > student_profile.completed_lessons {
             student_profile.completed_lessons += 1;
        }

        if student_profile.completed_lessons >= 10 {
            student_profile.is_graduated = true;
        }
        
        Ok(())
    }

    pub fn reset_progress(ctx: Context<ResetProgress>) -> Result<()> {
        let student_profile = &mut ctx.accounts.student_profile;
        student_profile.completed_lessons = 0;
        student_profile.is_graduated = false;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeStudent<'info> {
    #[account(
        init, 
        payer = signer, 
        space = 8 + 32 + 50 + 1 + 1 + 8,
        seeds = [b"student", signer.key().as_ref()], 
        bump
    )]
    pub student_profile: Account<'info, StudentProfile>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CompleteLesson<'info> {
    #[account(
        mut, 
        has_one = owner,
        seeds = [b"student", signer.key().as_ref()], 
        bump
    )]
    pub student_profile: Account<'info, StudentProfile>,
    pub signer: Signer<'info>,
}

#[derive(Accounts)]
pub struct ResetProgress<'info> {
    #[account(
        mut, 
        has_one = owner,
        seeds = [b"student", signer.key().as_ref()], 
        bump
    )]
    pub student_profile: Account<'info, StudentProfile>,
    pub signer: Signer<'info>,
}

#[account]
pub struct StudentProfile {
    pub owner: Pubkey,
    pub name: String,
    pub completed_lessons: u8,
    pub is_graduated: bool,
    pub enrolled_at: i64,
}
