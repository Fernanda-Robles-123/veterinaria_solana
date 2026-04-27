use anchor_lang::prelude::*;

declare_id!("4VW5BRjpWJB7YBhmiLJ9YnX1JDTQk181MUwvqomD5Cp6");

#[program]
pub mod veterinaria_solana {
    use super::*;

    pub fn crear_mascota(
        ctx: Context<CrearMascota>,
        nombre: String,
        especie: String,
        edad: u8,
    ) -> Result<()> {
        let mascota = &mut ctx.accounts.mascota;
        mascota.nombre = nombre;
        mascota.especie = especie;
        mascota.edad = edad;
        mascota.dueno = *ctx.accounts.user.key;
        Ok(())
    }

    pub fn crear_cita(
        ctx: Context<CrearCita>,
        fecha: String,
        motivo: String,
        estado: String,
    ) -> Result<()> {
        let cita = &mut ctx.accounts.cita;
        cita.fecha = fecha;
        cita.motivo = motivo;
        cita.estado = estado;
        cita.mascota = ctx.accounts.mascota.key();
        Ok(())
    }

    pub fn actualizar_cita2(ctx: Context<ActualizarCita>, nuevo_estado: String) -> Result<()> {
        let cita = &mut ctx.accounts.cita;
        cita.estado = nuevo_estado;
        Ok(())
    }

    pub fn eliminar_cita(ctx: Context<EliminarCita>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CrearMascota<'info> {
    #[account(init, payer = user, space = 8 + 100)]
    pub mascota: Account<'info, Mascota>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CrearCita<'info> {
    #[account(init, payer = user, space = 8 + 200)]
    pub cita: Account<'info, Cita>,
    #[account(mut)]
    pub mascota: Account<'info, Mascota>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ActualizarCita<'info> {
    #[account(mut)]
    pub cita: Account<'info, Cita>,
}

#[derive(Accounts)]
pub struct EliminarCita<'info> {
    #[account(mut, close = user)]
    pub cita: Account<'info, Cita>,
    #[account(mut)]
    pub user: Signer<'info>,
}

#[account]
pub struct Mascota {
    pub nombre: String,
    pub especie: String,
    pub edad: u8,
    pub dueno: Pubkey,
}

#[account]
pub struct Cita {
    pub fecha: String,
    pub motivo: String,
    pub estado: String,
    pub mascota: Pubkey,
}
